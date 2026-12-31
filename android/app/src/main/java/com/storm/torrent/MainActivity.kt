package com.storm.torrent

import android.Manifest
import android.annotation.SuppressLint
import android.app.Activity
import android.app.AlertDialog
import android.app.GameManager
import android.content.ActivityNotFoundException
import android.app.GameState
import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.graphics.Color
import android.net.Uri
import android.net.wifi.WifiManager
import android.os.Build
import android.os.Bundle
import android.os.Environment
import android.os.Handler
import android.os.Looper
import android.provider.DocumentsContract
import android.provider.OpenableColumns
import android.provider.Settings
import android.util.Log
import android.view.Gravity
import android.view.HapticFeedbackConstants
import android.view.KeyEvent
import android.view.View
import android.view.ViewGroup
import android.widget.Button
import android.widget.FrameLayout
import android.widget.LinearLayout
import android.widget.ProgressBar
import android.widget.ScrollView
import android.widget.TextView
import android.view.WindowInsets
import android.view.WindowInsetsController
import android.view.WindowManager
import android.webkit.CookieManager
import android.webkit.JavascriptInterface
import android.webkit.WebChromeClient
import android.webkit.WebResourceRequest
import android.webkit.WebSettings
import android.webkit.WebView
import android.webkit.WebViewClient
import android.widget.Toast
import android.window.OnBackInvokedCallback
import android.window.OnBackInvokedDispatcher
import org.json.JSONObject
import java.io.File
import java.io.FileOutputStream
import java.util.Locale
import kotlin.concurrent.thread

class MainActivity : Activity() {

    companion object {
        private const val REQ_STORAGE = 1001
        private const val REQ_NOTIFY = 1002
        private const val REQ_SCAN_QR = 2001
        private const val REQ_PICK_QR_IMAGE = 2002
        private const val REQ_PICK_TORRENT = 2003
        private const val REQ_PICK_FOLDER = 2004
        private const val MONOLITH_PREFS = "storm_monolith_prefs"
        private const val PREF_THEME = "theme_id"
        private const val PREF_ACCENT = "accent_hex"
        private const val PREF_LANG = "lang_code"

        fun normalizeMonolithTheme(raw: String?): String {
            val k = (raw ?: "midnight").trim().lowercase(Locale.ROOT).replace("-", "_")
            return when (k) {
                "day", "t01", "storm_day" -> "day"
                "night", "t02", "storm_night" -> "night"
                "midnight", "t03", "storm_midnight" -> "midnight"
                "dream", "t04", "storm_dream" -> "dream"
                "elements", "t05", "storm_elements" -> "elements"
                "gothic", "t06", "storm_gothic" -> "gothic"
                "energy", "t07", "storm_energy" -> "energy"
                "blade", "t08", "storm_blade" -> "blade"
                "electro", "t09", "storm_electro" -> "electro"
                "fantasy", "t10", "storm_fantasy" -> "fantasy"
                "cyberpunk_2077", "cyberpunk", "t11", "storm_cyberpunk_2077" -> "cyberpunk_2077"
                "warhammer_40k", "warhammer", "t12", "storm_warhammer_40k" -> "warhammer_40k"
                "city", "t13", "storm_city" -> "city"
                else -> "midnight"
            }
        }

        fun isLightTheme(themeId: String): Boolean {
            return when (normalizeMonolithTheme(themeId)) {
                "day", "dream", "elements", "city" -> true
                else -> false
            }
        }

        fun resolveMonolithBgColor(themeId: String): Int {
            return when (normalizeMonolithTheme(themeId)) {
                "day" -> Color.parseColor("#F8FAFD")
                "night" -> Color.parseColor("#06070A")
                "midnight" -> Color.parseColor("#0A091C")
                "dream" -> Color.parseColor("#E4D2FC")
                "elements" -> Color.parseColor("#EFEDE4")
                "gothic" -> Color.parseColor("#100B14")
                "energy" -> Color.parseColor("#09121E")
                "blade" -> Color.parseColor("#0F1216")
                "electro" -> Color.parseColor("#061522")
                "fantasy" -> Color.parseColor("#130E24")
                "cyberpunk_2077" -> Color.parseColor("#08070C")
                "warhammer_40k" -> Color.parseColor("#0B0908")
                "city" -> Color.parseColor("#B9C3D1")
                else -> Color.parseColor("#0A091C")
            }
        }
    }

    private var currentThemeId: String = "midnight"
    private var currentAccentHex: String = "#8B5CF6"
    private var currentLangCode: String = "en"

    private lateinit var webView: WebView
    private var splashView: View? = null
    private var splashStatusView: TextView? = null
    @Volatile
    private var serverPort: Int = 0
    @Volatile
    private var sessionToken: String = ""
    @Volatile
    private var serverReady: Boolean = false
    @Volatile
    private var foregroundActive: Boolean = false
    private val pendingExternalUris = ArrayList<Uri>()
    private val pendingLock = Any()
    private var storagePromoted: Boolean = false
    private var requestedPermsOnce: Boolean = false
    private var backCallback: OnBackInvokedCallback? = null
    private var multicastLock: WifiManager.MulticastLock? = null
    private val mainHandler = Handler(Looper.getMainLooper())
    private val multicastReleaseRunnable = Runnable { releaseMulticastLock() }

    private val stormRoot: File
        get() = File(Environment.getExternalStorageDirectory(), "STORM TORRENT")

    private fun hasAllFilesAccess(): Boolean {
        return if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            Environment.isExternalStorageManager()
        } else {
            checkSelfPermission(Manifest.permission.WRITE_EXTERNAL_STORAGE) == PackageManager.PERMISSION_GRANTED
        }
    }

    private fun activeDataDir(): File {
        return if (hasAllFilesAccess()) {
            stormRoot.also { ensureSubdirs(it) }
        } else {
            File(filesDir, "storm_torrent_fallback").also { ensureSubdirs(it) }
        }
    }

    private fun ensureSubdirs(root: File) {
        try {
            root.mkdirs()
            for (sub in listOf("Downloads", "torrents", "settings", "updates", "logs", "exports")) {
                File(root, sub).mkdirs()
            }
        } catch (e: Exception) { android.util.Log.d("StormTorrent", e.message ?: "ignored") }
    }

    private fun detectOsLanguage(): String {
        val loc = Locale.getDefault()
        return when (loc.language.lowercase(Locale.ROOT)) {
            "de" -> "de"
            "en" -> "en"
            "es" -> "es"
            "fr" -> "fr"
            "it" -> "it"
            "pt" -> "pt-BR"
            "vi" -> "vi"
            "be" -> "be"
            "ru" -> "ru"
            "uk" -> "uk"
            "ur" -> "ur"
            "ar" -> "ar"
            "hi" -> "hi"
            "bn" -> "bn"
            "ja" -> "ja"
            "zh" -> "zh"
            else -> "en"
        }
    }

    @SuppressLint("SetJavaScriptEnabled")
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)

        window.statusBarColor = Color.TRANSPARENT
        window.navigationBarColor = Color.TRANSPARENT
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
            window.isNavigationBarContrastEnforced = false
            window.isStatusBarContrastEnforced = false
        }
        enablePhoneGameBoosterIntegration()

        val prefs = getSharedPreferences(MONOLITH_PREFS, Context.MODE_PRIVATE)
        currentThemeId = normalizeMonolithTheme(prefs.getString(PREF_THEME, "midnight"))
        currentAccentHex = prefs.getString(PREF_ACCENT, "#8B5CF6") ?: "#8B5CF6"
        currentLangCode = prefs.getString(PREF_LANG, detectOsLanguage()) ?: detectOsLanguage()

        val initialBg = resolveMonolithBgColor(currentThemeId)
        val initialFg = if (isLightTheme(currentThemeId)) Color.BLACK else Color.WHITE
        val accentColor = try {
            if (Regex("^#[0-9a-fA-F]{6}$").matches(currentAccentHex)) Color.parseColor(currentAccentHex) else Color.parseColor("#8B5CF6")
        } catch (e: Exception) {
            Log.d("StormTorrent", "accent parse fallback: ${e.message}")
            Color.parseColor("#8B5CF6")
        }

        val rootFrame = FrameLayout(this).apply {
            setBackgroundColor(initialBg)
        }

        webView = WebView(this)
        webView.setBackgroundColor(initialBg)
        val ws = webView.settings
        ws.javaScriptEnabled = true
        ws.domStorageEnabled = true
        ws.databaseEnabled = true
        ws.allowFileAccess = false
        ws.allowContentAccess = false
        ws.mixedContentMode = WebSettings.MIXED_CONTENT_NEVER_ALLOW
        ws.cacheMode = WebSettings.LOAD_DEFAULT
        ws.setSupportZoom(false)
        ws.builtInZoomControls = false
        ws.displayZoomControls = false
        ws.useWideViewPort = true
        ws.loadWithOverviewMode = false
        ws.textZoom = 100
        ws.mediaPlaybackRequiresUserGesture = false

        val cm = CookieManager.getInstance()
        cm.setAcceptCookie(true)
        cm.setAcceptThirdPartyCookies(webView, false)

        webView.webChromeClient = WebChromeClient()
        webView.webViewClient = object : WebViewClient() {
            override fun shouldOverrideUrlLoading(view: WebView?, request: WebResourceRequest?): Boolean {
                val u = request?.url?.toString() ?: return false
                val curOrigin = if (serverPort > 0) "http://127.0.0.1:$serverPort/" else ""
                if ((curOrigin.isNotEmpty() && u.startsWith(curOrigin)) || u == "about:blank") return false
                if (u.startsWith("https://") || u.startsWith("http://")) {
                    runCatching { startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(u))) }
                        .onFailure { e -> Log.d("StormTorrent", "open external url failed: ${e.message}") }
                }
                return true
            }

            override fun onPageFinished(view: WebView?, url: String?) {
                super.onPageFinished(view, url)
                if (url != null && url.startsWith("http://127.0.0.1:")) {
                    view?.evaluateJavascript("document.documentElement.classList.add('is-android');", null)
                    pushSafeInsets()
                    splashView?.visibility = View.GONE
                }
            }
        }
        webView.addJavascriptInterface(StormAndroidBridge(), "StormAndroid")
        rootFrame.addView(
            webView,
            FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.MATCH_PARENT
            )
        )

        val splash = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            gravity = Gravity.CENTER
            setBackgroundColor(initialBg)
            val title = TextView(this@MainActivity).apply {
                text = "STORM TORRENT"
                setTextColor(accentColor)
                textSize = 22f
                letterSpacing = 0.08f
                gravity = Gravity.CENTER
            }
            val status = TextView(this@MainActivity).apply {
                text = "3.2.0"
                setTextColor(initialFg)
                textSize = 13f
                alpha = 0.72f
                gravity = Gravity.CENTER
                setPadding(0, 12, 0, 24)
            }
            splashStatusView = status
            val spinner = ProgressBar(this@MainActivity).apply {
                isIndeterminate = true
                indeterminateTintList = android.content.res.ColorStateList.valueOf(accentColor)
            }
            addView(title)
            addView(status)
            addView(spinner)
        }
        splashView = splash
        rootFrame.addView(
            splash,
            FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.MATCH_PARENT
            )
        )

        setContentView(rootFrame)
        applyImmersiveFullscreen()
        applySystemBarsAppearance(currentThemeId)
        window.decorView.post {
            if (!isFinishing && !isDestroyed) {
                applyImmersiveFullscreen()
                applySystemBarsAppearance(currentThemeId)
            }
        }

        rootFrame.setOnApplyWindowInsetsListener { _, insets ->
            pushSafeInsets(insets)
            insets
        }

        if (!requestedPermsOnce) {
            requestedPermsOnce = true
            ensurePermissionsOnStart()
        }
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
            val cb = OnBackInvokedCallback { dispatchBackToWebView() }
            backCallback = cb
            onBackInvokedDispatcher.registerOnBackInvokedCallback(
                OnBackInvokedDispatcher.PRIORITY_DEFAULT,
                cb
            )
        }
        acquireMulticastLockBriefly(15_000L)
        handleIncomingIntent(intent)

        storagePromoted = hasAllFilesAccess()
        val privatePath = filesDir.absolutePath
        val osLang = detectOsLanguage()
        thread(name = "StormCoreStart") {
            val hadAccess = hasAllFilesAccess()
            val dataDir = activeDataDir()
            val endpoint = runCatching {
                RustCore.startServer(dataDir.absolutePath, privatePath, osLang)
            }.onFailure { e ->
                Log.e("StormTorrent", "startServer failed: ${e.message}")
            }.getOrDefault("")
            val parts = endpoint.split(":", limit = 2)
            val port = parts.getOrNull(0)?.toIntOrNull() ?: 0
            val token = parts.getOrNull(1) ?: ""
            // Promote immediately if storage permission was granted mid-startup
            if (port > 0 && !hadAccess && hasAllFilesAccess()) {
                val root = stormRoot
                ensureSubdirs(root)
                runCatching { RustCore.updateStoragePaths(root.absolutePath, privatePath, osLang) }
                    .onFailure { e -> Log.w("StormTorrent", "mid-start storage promote failed: ${e.message}") }
                storagePromoted = true
            }
            serverPort = port
            sessionToken = token
            serverReady = port > 0
            val queued = synchronized(pendingLock) {
                val copy = ArrayList(pendingExternalUris)
                pendingExternalUris.clear()
                copy
            }
            runOnUiThread {
                if (isFinishing || isDestroyed) return@runOnUiThread
                if (port > 0) {
                    webView.loadUrl("http://127.0.0.1:$port/?token=$token")
                } else {
                    splashStatusView?.text = "Failed to start core engine"
                }
            }
            if (port > 0) {
                for (u in queued) {
                    processExternalUriAsync(u)
                }
            }
        }
    }

    override fun onNewIntent(intent: Intent?) {
        super.onNewIntent(intent)
        if (intent != null) handleIncomingIntent(intent)
    }

    override fun onResume() {
        super.onResume()
        window.decorView.post {
            if (!isFinishing && !isDestroyed && !isKeyboardVisible()) {
                applyImmersiveFullscreen()
                applySystemBarsAppearance(currentThemeId)
            }
        }
        acquireMulticastLockBriefly(12_000L)
        if (!storagePromoted && hasAllFilesAccess()) {
            storagePromoted = true
            val rootPath = stormRoot.absolutePath
            val privatePath = filesDir.absolutePath
            val lang = detectOsLanguage()
            ensureSubdirs(stormRoot)
            thread(name = "StormStoragePromote") {
                val ok = runCatching {
                    RustCore.updateStoragePaths(rootPath, privatePath, lang)
                }.onFailure { e ->
                    Log.w("StormTorrent", "updateStoragePaths failed: ${e.message}")
                }.getOrDefault(false)
                Log.i("StormTorrent", "Storage promoted to $rootPath (ok=$ok)")
                if (::webView.isInitialized) {
                    val escaped = JSONObject.quote(rootPath)
                    webView.post {
                        if (!isFinishing && !isDestroyed) {
                            webView.evaluateJavascript(
                                "window.__stormStorageReady && window.__stormStorageReady($escaped);",
                                null
                            )
                        }
                    }
                }
            }
        }
    }

    override fun onPause() {
        releaseMulticastLock()
        super.onPause()
    }

    override fun onDestroy() {
        mainHandler.removeCallbacksAndMessages(null)
        releaseMulticastLock()
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
            backCallback?.let { cb ->
                runCatching { onBackInvokedDispatcher.unregisterOnBackInvokedCallback(cb) }
                    .onFailure { e -> Log.d("StormTorrent", "unregister back callback: ${e.message}") }
            }
        }
        if (::webView.isInitialized) {
            runCatching {
                (webView.parent as? ViewGroup)?.removeView(webView)
                webView.stopLoading()
                webView.removeJavascriptInterface("StormAndroid")
                webView.loadUrl("about:blank")
                webView.clearHistory()
                webView.destroy()
            }.onFailure { e -> Log.d("StormTorrent", "webView destroy: ${e.message}") }
        }
        if (isFinishing && !isChangingConfigurations && !foregroundActive) {
            TorrentForegroundService.setActive(this, false, "")
            runCatching { RustCore.stopServer() }
                .onFailure { e -> Log.d("StormTorrent", "stopServer in onDestroy: ${e.message}") }
        }
        super.onDestroy()
    }

    override fun onWindowFocusChanged(hasFocus: Boolean) {
        super.onWindowFocusChanged(hasFocus)
        if (hasFocus && !isKeyboardVisible()) {
            applyImmersiveFullscreen()
        }
    }

    private fun acquireMulticastLockBriefly(durationMs: Long) {
        runCatching {
            mainHandler.removeCallbacks(multicastReleaseRunnable)
            val wm = applicationContext.getSystemService(Context.WIFI_SERVICE) as? WifiManager ?: return
            if (multicastLock == null) {
                multicastLock = wm.createMulticastLock("storm_torrent_lan_discovery").apply {
                    setReferenceCounted(false)
                }
            }
            if (multicastLock?.isHeld == false) {
                multicastLock?.acquire()
            }
            mainHandler.postDelayed(multicastReleaseRunnable, durationMs.coerceIn(1_000L, 60_000L))
        }
    }

    private fun releaseMulticastLock() {
        mainHandler.removeCallbacks(multicastReleaseRunnable)
        runCatching {
            if (multicastLock?.isHeld == true) {
                multicastLock?.release()
            }
        }
    }

    private fun isKeyboardVisible(insets: WindowInsets? = null): Boolean {
        val wi = (insets ?: if (::webView.isInitialized) webView.rootWindowInsets else null) ?: return false
        return if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            wi.isVisible(WindowInsets.Type.ime())
        } else {
            @Suppress("DEPRECATION")
            wi.systemWindowInsetBottom > (resources.displayMetrics.heightPixels * 0.15f)
        }
    }

    private fun applyImmersiveFullscreen() {
        val decor = window.peekDecorView() ?: return
        @Suppress("DEPRECATION")
        run {
            window.statusBarColor = Color.TRANSPARENT
            window.navigationBarColor = Color.TRANSPARENT
        }
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
            window.isNavigationBarContrastEnforced = false
            window.isStatusBarContrastEnforced = false
        }
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.P) {
            window.attributes = window.attributes.apply {
                layoutInDisplayCutoutMode = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
                    WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_ALWAYS
                } else {
                    WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_SHORT_EDGES
                }
            }
        }
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            runCatching {
                window.setDecorFitsSystemWindows(false)
                (decor.windowInsetsController ?: window.insetsController)?.let { ctrl ->
                    ctrl.systemBarsBehavior = WindowInsetsController.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE
                    ctrl.hide(WindowInsets.Type.statusBars() or WindowInsets.Type.navigationBars())
                }
            }
        } else {
            @Suppress("DEPRECATION")
            decor.systemUiVisibility = (
                View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY or
                    View.SYSTEM_UI_FLAG_LAYOUT_STABLE or
                    View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION or
                    View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN or
                    View.SYSTEM_UI_FLAG_HIDE_NAVIGATION or
                    View.SYSTEM_UI_FLAG_FULLSCREEN
            )
        }
        applySystemBarsAppearance(currentThemeId)
    }

    private fun applySystemBarsAppearance(themeId: String) {
        val decor = window.peekDecorView() ?: return
        val light = isLightTheme(themeId)
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            runCatching {
                val mask = WindowInsetsController.APPEARANCE_LIGHT_STATUS_BARS or
                    WindowInsetsController.APPEARANCE_LIGHT_NAVIGATION_BARS
                (decor.windowInsetsController ?: window.insetsController)
                    ?.setSystemBarsAppearance(if (light) mask else 0, mask)
            }.onFailure { e -> Log.d("StormTorrent", "setSystemBarsAppearance: ${e.message}") }
        } else if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.M) {
            @Suppress("DEPRECATION")
            var flags = decor.systemUiVisibility
            @Suppress("DEPRECATION")
            flags = if (light) {
                flags or View.SYSTEM_UI_FLAG_LIGHT_STATUS_BAR
            } else {
                flags and View.SYSTEM_UI_FLAG_LIGHT_STATUS_BAR.inv()
            }
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
                @Suppress("DEPRECATION")
                flags = if (light) {
                    flags or View.SYSTEM_UI_FLAG_LIGHT_NAVIGATION_BAR
                } else {
                    flags and View.SYSTEM_UI_FLAG_LIGHT_NAVIGATION_BAR.inv()
                }
            }
            @Suppress("DEPRECATION")
            decor.systemUiVisibility = flags
        }
    }

    private fun pushSafeInsets(insets: WindowInsets? = null) {
        if (!::webView.isInitialized) return
        val density = resources.displayMetrics.density.coerceAtLeast(1f)
        val wi = insets ?: webView.rootWindowInsets ?: return
        var topPx = 0
        var botPx = 0
        var leftPx = 0
        var rightPx = 0
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            val cutout = wi.getInsets(WindowInsets.Type.displayCutout())
            val sbVis = wi.isVisible(WindowInsets.Type.statusBars())
            val navVis = wi.isVisible(WindowInsets.Type.navigationBars())
            val imeVis = wi.isVisible(WindowInsets.Type.ime())
            val sbTop = if (sbVis) wi.getInsets(WindowInsets.Type.statusBars()).top else 0
            val navBot = if (navVis) wi.getInsets(WindowInsets.Type.navigationBars()).bottom else 0
            val imeBot = if (imeVis) wi.getInsets(WindowInsets.Type.ime()).bottom else 0
            topPx = maxOf(cutout.top, sbTop)
            botPx = maxOf(cutout.bottom, if (imeVis) imeBot else navBot)
            leftPx = maxOf(cutout.left, if (navVis) wi.getInsets(WindowInsets.Type.navigationBars()).left else 0)
            rightPx = maxOf(cutout.right, if (navVis) wi.getInsets(WindowInsets.Type.navigationBars()).right else 0)
        } else {
            val cutoutTop = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.P) wi.displayCutout?.safeInsetTop ?: 0 else 0
            val cutoutLeft = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.P) wi.displayCutout?.safeInsetLeft ?: 0 else 0
            val cutoutRight = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.P) wi.displayCutout?.safeInsetRight ?: 0 else 0
            val kb = isKeyboardVisible(wi)
            topPx = cutoutTop
            @Suppress("DEPRECATION")
            botPx = if (kb) wi.systemWindowInsetBottom else 0
            leftPx = cutoutLeft
            rightPx = cutoutRight
        }
        val t = (topPx / density).toInt()
        val b = (botPx / density).toInt()
        val l = (leftPx / density).toInt()
        val r = (rightPx / density).toInt()
        webView.post {
            webView.evaluateJavascript("window.__stormSafeInsets && window.__stormSafeInsets($t,$b,$l,$r);", null)
        }
    }

    private fun enablePhoneGameBoosterIntegration() {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            runCatching {
                display?.supportedModes?.maxByOrNull { it.refreshRate }?.let { maxMode ->
                    window.attributes = window.attributes.apply {
                        preferredDisplayModeId = maxMode.modeId
                    }
                }
            }
        }
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
            runCatching {
                val gm = getSystemService(GameManager::class.java)
                gm?.setGameState(GameState(false, GameState.MODE_GAMEPLAY_UNINTERRUPTIBLE))
            }
        }
    }

    private fun ensurePermissionsOnStart() {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            if (!Environment.isExternalStorageManager()) {
                openAllFilesSettings()
            }
        } else {
            if (checkSelfPermission(Manifest.permission.WRITE_EXTERNAL_STORAGE) != PackageManager.PERMISSION_GRANTED) {
                requestPermissions(
                    arrayOf(
                        Manifest.permission.READ_EXTERNAL_STORAGE,
                        Manifest.permission.WRITE_EXTERNAL_STORAGE
                    ),
                    REQ_STORAGE
                )
            }
        }
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
            if (checkSelfPermission(Manifest.permission.POST_NOTIFICATIONS) != PackageManager.PERMISSION_GRANTED) {
                requestPermissions(arrayOf(Manifest.permission.POST_NOTIFICATIONS), REQ_NOTIFY)
            }
        }
    }

    private fun openAllFilesSettings() {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            val intent = Intent(
                Settings.ACTION_MANAGE_APP_ALL_FILES_ACCESS_PERMISSION,
                Uri.parse("package:$packageName")
            )
            if (runCatching { startActivity(intent) }.isFailure) {
                runCatching { startActivity(Intent(Settings.ACTION_MANAGE_ALL_FILES_ACCESS_PERMISSION)) }
            }
        } else {
            ensurePermissionsOnStart()
        }
    }

    private fun handleIncomingIntent(intent: Intent) {
        if (intent.action != Intent.ACTION_VIEW) return
        val uri = intent.data ?: return
        if (!serverReady) {
            synchronized(pendingLock) {
                pendingExternalUris.add(uri)
            }
            return
        }
        processExternalUriAsync(uri)
    }

    private fun processExternalUriAsync(uri: Uri) {
        val scheme = uri.scheme?.lowercase(Locale.ROOT) ?: ""
        if (scheme == "magnet") {
            val magnetStr = uri.toString()
            thread {
                runCatching { RustCore.addExternalUri(magnetStr) }
                    .onFailure { e -> Log.d("StormTorrent", "addExternalUri magnet: ${e.message}") }
                deliverExternalUriToWeb(magnetStr)
            }
            return
        }
        thread {
            val local = copyUriToTorrentsDir(uri)
            if (local != null) {
                runCatching { RustCore.addExternalUri(local.absolutePath) }
                    .onFailure { e -> Log.d("StormTorrent", "addExternalUri file: ${e.message}") }
                deliverExternalUriToWeb(local.absolutePath)
            }
        }
    }

    private fun deliverExternalUriToWeb(value: String) {
        if (!::webView.isInitialized) return
        val escaped = JSONObject.quote(value)
        webView.post {
            webView.evaluateJavascript(
                "window.__stormExternalUri && window.__stormExternalUri($escaped);",
                null
            )
        }
    }

    private fun deliverQrResult(text: String) {
        if (!::webView.isInitialized) return
        val escaped = JSONObject.quote(text)
        webView.post {
            webView.evaluateJavascript(
                "window.__stormOnQrScanned && window.__stormOnQrScanned($escaped); window.__stormQrResult && window.__stormQrResult($escaped);",
                null
            )
        }
    }

    private fun queryDisplayName(uri: Uri): String {
        var name = ""
        runCatching {
            contentResolver.query(uri, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)?.use { c ->
                if (c.moveToFirst()) {
                    val idx = c.getColumnIndex(OpenableColumns.DISPLAY_NAME)
                    if (idx >= 0) name = c.getString(idx) ?: ""
                }
            }
        }
        if (name.isBlank()) {
            name = uri.lastPathSegment?.substringAfterLast('/') ?: "download.torrent"
        }
        return name.replace(Regex("[\\\\/:*?\"<>|\\x00-\\x1f]"), "_").trim().ifBlank { "download.torrent" }
    }

    private fun copyUriToTorrentsDir(uri: Uri): File? {
        return try {
            val dir = File(activeDataDir(), "torrents").also { it.mkdirs() }
            var name = queryDisplayName(uri)
            if (!name.lowercase(Locale.ROOT).endsWith(".torrent")) {
                name = "$name.torrent"
            }
            var out = File(dir, name)
            if (out.exists()) {
                val base = name.substringBeforeLast('.', name)
                out = File(dir, "${base}_${System.currentTimeMillis() % 100000}.torrent")
            }
            contentResolver.openInputStream(uri)?.use { input ->
                FileOutputStream(out).use { output ->
                    input.copyTo(output, 64 * 1024)
                }
            } ?: return null
            out
        } catch (e: Exception) {
            Log.d("StormTorrent", "copyUriToTorrentsDir failed: ${e.message}")
            null
        }
    }

    @Deprecated("Legacy activity result API without AndroidX")
    override fun onActivityResult(requestCode: Int, resultCode: Int, data: Intent?) {
        super.onActivityResult(requestCode, resultCode, data)
        if (resultCode != RESULT_OK || data == null) return

        when (requestCode) {
            REQ_SCAN_QR -> {
                val qrText = data.getStringExtra(QrScannerActivity.EXTRA_QR_TEXT)
                if (!qrText.isNullOrBlank()) {
                    deliverQrResult(qrText)
                }
            }
            REQ_PICK_QR_IMAGE -> {
                val uri = data.data ?: return
                thread {
                    val qrText = QrScannerActivity.decodeQrFromUri(contentResolver, uri)
                    if (!qrText.isNullOrBlank()) {
                        deliverQrResult(qrText)
                    } else {
                        runOnUiThread {
                            Toast.makeText(this, "QR code not found in image", Toast.LENGTH_SHORT).show()
                        }
                    }
                }
            }
            REQ_PICK_TORRENT -> {
                val uri = data.data ?: return
                thread {
                    val local = copyUriToTorrentsDir(uri)
                    if (local != null) {
                        runCatching { RustCore.addExternalUri(local.absolutePath) }
                        deliverExternalUriToWeb(local.absolutePath)
                    }
                }
            }
            REQ_PICK_FOLDER -> {
                val uri = data.data ?: return
                runCatching {
                    val takeFlags = data.flags and (
                        Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_GRANT_WRITE_URI_PERMISSION
                    )
                    if (takeFlags != 0) {
                        contentResolver.takePersistableUriPermission(uri, takeFlags)
                    }
                }.onFailure { e ->
                    Log.d("StormTorrent", "takePersistableUriPermission: ${e.message}")
                }
                val resolved = resolveTreeUriToPath(uri)
                if (resolved != null) {
                    deliverPickedFolderToWeb(resolved)
                } else {
                    showBuiltinFolderBrowser()
                }
            }
        }
    }

    private fun resolveTreeUriToPath(uri: Uri): String? {
        return try {
            if (uri.scheme.equals("file", ignoreCase = true)) {
                return uri.path?.takeIf { it.isNotBlank() }
            }
            val docId = DocumentsContract.getTreeDocumentId(uri) ?: return null
            val parts = docId.split(":", limit = 2)
            val vol = parts.getOrNull(0)?.trim().orEmpty()
            val rel = parts.getOrNull(1)?.trim('/') .orEmpty()
            if (rel.split('/').any { it == ".." }) return null
            val base = when {
                vol.equals("primary", ignoreCase = true) -> Environment.getExternalStorageDirectory().absolutePath
                vol.equals("home", ignoreCase = true) -> File(Environment.getExternalStorageDirectory(), "Documents").absolutePath
                vol.isNotEmpty() && !vol.contains("/") && !vol.contains("\\") && !vol.contains("..") -> "/storage/$vol"
                else -> return null
            }
            val candidate = if (rel.isEmpty()) base else "$base/$rel"
            val f = File(candidate)
            if (f.exists() || f.parentFile?.exists() == true) f.absolutePath else null
        } catch (e: Exception) {
            Log.d("StormTorrent", "resolveTreeUriToPath failed: ${e.message}")
            null
        }
    }

    private fun deliverPickedFolderToWeb(path: String) {
        if (!::webView.isInitialized) return
        val escaped = JSONObject.quote(path)
        webView.post {
            webView.evaluateJavascript(
                "window.__stormFolderPicked && window.__stormFolderPicked($escaped);",
                null
            )
        }
    }

    private fun availableStorageRoots(): List<File> {
        val roots = mutableListOf<File>()
        val primary = Environment.getExternalStorageDirectory()
        if (primary.exists() && primary.canRead()) roots.add(primary)
        File("/storage").listFiles()?.forEach { f ->
            if (f.isDirectory && f.canRead() &&
                f.name != "emulated" && f.name != "self" &&
                f.absolutePath != primary.absolutePath
            ) {
                roots.add(f)
            }
        }
        if (roots.isEmpty()) roots.add(activeDataDir())
        return roots
    }

    private fun launchSafeTorrentPicker() {
        val openDoc = Intent(Intent.ACTION_OPEN_DOCUMENT).apply {
            addCategory(Intent.CATEGORY_OPENABLE)
            type = "*/*"
            putExtra(
                Intent.EXTRA_MIME_TYPES,
                arrayOf("application/x-bittorrent", "application/octet-stream", "*/*")
            )
        }
        try {
            startActivityForResult(openDoc, REQ_PICK_TORRENT)
            return
        } catch (e: ActivityNotFoundException) {
            Log.d("StormTorrent", "ACTION_OPEN_DOCUMENT unavailable: ${e.message}")
            // Fallback 1: ACTION_GET_CONTENT for MIUI/Redmi ROMs lacking DocumentsUI (Law 67)
        } catch (e: Throwable) { Log.d("StormTorrent", e.message ?: "ignored") }
        val getContent = Intent(Intent.ACTION_GET_CONTENT).apply {
            addCategory(Intent.CATEGORY_OPENABLE)
            type = "*/*"
        }
        try {
            startActivityForResult(Intent.createChooser(getContent, "STORM TORRENT"), REQ_PICK_TORRENT)
            return
        } catch (e: Throwable) {
            Log.d("StormTorrent", "ACTION_GET_CONTENT unavailable: ${e.message}")
            // Fallback 2: Built-in native file browser for No-SAF devices
        }
        showBuiltinFileBrowser(forQrImage = false)
    }

    private fun launchSafeQrImagePicker() {
        val openDoc = Intent(Intent.ACTION_OPEN_DOCUMENT).apply {
            addCategory(Intent.CATEGORY_OPENABLE)
            type = "image/*"
        }
        try {
            startActivityForResult(openDoc, REQ_PICK_QR_IMAGE)
            return
        } catch (e: ActivityNotFoundException) { android.util.Log.d("StormTorrent", e.message ?: "ignored") } catch (e: Throwable) { android.util.Log.d("StormTorrent", e.message ?: "ignored") }
        val getContent = Intent(Intent.ACTION_GET_CONTENT).apply {
            addCategory(Intent.CATEGORY_OPENABLE)
            type = "image/*"
        }
        try {
            startActivityForResult(Intent.createChooser(getContent, "STORM TORRENT"), REQ_PICK_QR_IMAGE)
            return
        } catch (e: Throwable) { android.util.Log.d("StormTorrent", e.message ?: "ignored") }
        showBuiltinFileBrowser(forQrImage = true)
    }

    private fun launchSafeFolderPicker() {
        val treeIntent = Intent(Intent.ACTION_OPEN_DOCUMENT_TREE).apply {
            addFlags(
                Intent.FLAG_GRANT_READ_URI_PERMISSION or
                    Intent.FLAG_GRANT_WRITE_URI_PERMISSION or
                    Intent.FLAG_GRANT_PERSISTABLE_URI_PERMISSION
            )
        }
        try {
            startActivityForResult(treeIntent, REQ_PICK_FOLDER)
            return
        } catch (e: ActivityNotFoundException) { android.util.Log.d("StormTorrent", e.message ?: "ignored") } catch (e: Throwable) { android.util.Log.d("StormTorrent", e.message ?: "ignored") }
        showBuiltinFolderBrowser()
    }

    private fun showBuiltinFileBrowser(forQrImage: Boolean) {
        val roots = availableStorageRoots()
        var currentDir = roots.first()
        val container = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(24, 16, 24, 8)
        }
        val pathText = TextView(this).apply {
            textSize = 12f
            setPadding(0, 0, 0, 12)
        }
        val rootsRow = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.START
        }
        val listWrap = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
        val scroll = ScrollView(this).apply { addView(listWrap) }
        container.addView(rootsRow)
        container.addView(pathText)
        container.addView(scroll, LinearLayout.LayoutParams(LinearLayout.LayoutParams.MATCH_PARENT, 760))

        lateinit var dialog: AlertDialog
        fun render() {
            pathText.text = currentDir.absolutePath
            listWrap.removeAllViews()
            currentDir.parentFile?.takeIf { it.canRead() }?.let { parent ->
                listWrap.addView(Button(this).apply {
                    text = ".. (${parent.name.ifBlank { "/" }})"
                    isAllCaps = false
                    gravity = Gravity.START or Gravity.CENTER_VERTICAL
                    setOnClickListener { currentDir = parent; render() }
                })
            }
            val children = currentDir.listFiles()
                ?.sortedWith(compareBy({ !it.isDirectory }, { it.name.lowercase(Locale.ROOT) }))
                ?: emptyList()
            for (f in children) {
                if (f.isDirectory) {
                    listWrap.addView(Button(this).apply {
                        text = "[DIR] ${f.name}"
                        isAllCaps = false
                        gravity = Gravity.START or Gravity.CENTER_VERTICAL
                        setOnClickListener { currentDir = f; render() }
                    })
                } else {
                    val lower = f.name.lowercase(Locale.ROOT)
                    val okExt = if (forQrImage) {
                        lower.endsWith(".png") || lower.endsWith(".jpg") || lower.endsWith(".jpeg") || lower.endsWith(".webp")
                    } else {
                        lower.endsWith(".torrent")
                    }
                    if (!okExt) continue
                    listWrap.addView(Button(this).apply {
                        text = f.name
                        isAllCaps = false
                        gravity = Gravity.START or Gravity.CENTER_VERTICAL
                        setOnClickListener {
                            dialog.dismiss()
                            if (forQrImage) {
                                thread {
                                    val qrText = QrScannerActivity.decodeQrFromUri(contentResolver, Uri.fromFile(f))
                                    if (!qrText.isNullOrBlank()) deliverQrResult(qrText)
                                }
                            } else {
                                thread {
                                    runCatching { RustCore.addExternalUri(f.absolutePath) }
                                    deliverExternalUriToWeb(f.absolutePath)
                                }
                            }
                        }
                    })
                }
            }
        }
        roots.forEachIndexed { idx, r ->
            rootsRow.addView(Button(this).apply {
                text = if (idx == 0) "Storage" else r.name
                isAllCaps = false
                setOnClickListener { currentDir = r; render() }
            })
        }
        dialog = AlertDialog.Builder(this)
            .setTitle(if (forQrImage) "QR Image" else "STORM TORRENT")
            .setView(container)
            .setNegativeButton("Cancel", null)
            .create()
        render()
        dialog.show()
    }

    private fun showBuiltinFolderBrowser() {
        val roots = availableStorageRoots()
        var currentDir = roots.first()
        val container = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(24, 16, 24, 8)
        }
        val pathText = TextView(this).apply {
            textSize = 12f
            setPadding(0, 0, 0, 12)
        }
        val listWrap = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
        val scroll = ScrollView(this).apply { addView(listWrap) }
        container.addView(pathText)
        container.addView(scroll, LinearLayout.LayoutParams(LinearLayout.LayoutParams.MATCH_PARENT, 720))

        fun render() {
            pathText.text = currentDir.absolutePath
            listWrap.removeAllViews()
            currentDir.parentFile?.takeIf { it.canRead() }?.let { parent ->
                listWrap.addView(Button(this).apply {
                    text = ".. (${parent.name.ifBlank { "/" }})"
                    isAllCaps = false
                    gravity = Gravity.START or Gravity.CENTER_VERTICAL
                    setOnClickListener { currentDir = parent; render() }
                })
            }
            currentDir.listFiles()
                ?.filter { it.isDirectory && it.canRead() }
                ?.sortedBy { it.name.lowercase(Locale.ROOT) }
                ?.forEach { dir ->
                    listWrap.addView(Button(this).apply {
                        text = "[DIR] ${dir.name}"
                        isAllCaps = false
                        gravity = Gravity.START or Gravity.CENTER_VERTICAL
                        setOnClickListener { currentDir = dir; render() }
                    })
                }
        }
        render()
        AlertDialog.Builder(this)
            .setTitle("STORM TORRENT")
            .setView(container)
            .setNegativeButton("Cancel", null)
            .setPositiveButton("OK") { _, _ ->
                deliverPickedFolderToWeb(currentDir.absolutePath)
            }
            .show()
    }

    private fun dispatchBackToWebView() {
        if (!::webView.isInitialized) {
            finish()
            return
        }
        webView.evaluateJavascript(
            "(function(){ if (typeof window.__stormOnBack === 'function' && window.__stormOnBack()) return 'handled'; if (typeof window.__stormMobileBack === 'function' && window.__stormMobileBack()) return 'handled'; if (typeof window.__stormAndroidExitConfirm === 'function') { window.__stormAndroidExitConfirm(); return 'confirm'; } return 'exit'; })()"
        ) { res ->
            val cleaned = res?.trim('"')
            if (cleaned != "handled" && cleaned != "confirm") {
                runOnUiThread { finish() }
            }
        }
    }

    override fun onKeyDown(keyCode: Int, event: KeyEvent?): Boolean {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.TIRAMISU && keyCode == KeyEvent.KEYCODE_BACK) {
            dispatchBackToWebView()
            return true
        }
        return super.onKeyDown(keyCode, event)
    }

    @Deprecated("Back press")
    override fun onBackPressed() {
        dispatchBackToWebView()
    }

    inner class StormAndroidBridge {
        @JavascriptInterface
        fun isNativeApp(): Boolean = true

        @JavascriptInterface
        fun syncTheme(theme: String, accent: String, lang: String) {
            val normTheme = normalizeMonolithTheme(theme)
            val normAccent = if (Regex("^#[0-9a-fA-F]{6}$").matches(accent.trim())) accent.trim() else "#8B5CF6"
            val normLang = lang.trim().ifBlank { detectOsLanguage() }
            currentThemeId = normTheme
            currentAccentHex = normAccent
            currentLangCode = normLang
            getSharedPreferences(MONOLITH_PREFS, Context.MODE_PRIVATE).edit()
                .putString(PREF_THEME, normTheme)
                .putString(PREF_ACCENT, normAccent)
                .putString(PREF_LANG, normLang)
                .apply()
            runOnUiThread {
                if (::webView.isInitialized) {
                    webView.setBackgroundColor(resolveMonolithBgColor(normTheme))
                }
                applySystemBarsAppearance(normTheme)
            }
        }

        @JavascriptInterface
        fun scanQr() {
            runOnUiThread {
                val i = Intent(this@MainActivity, QrScannerActivity::class.java).apply {
                    putExtra(QrScannerActivity.EXTRA_THEME, currentThemeId)
                    putExtra(QrScannerActivity.EXTRA_ACCENT, currentAccentHex)
                    putExtra(QrScannerActivity.EXTRA_LANG, currentLangCode)
                }
                startActivityForResult(i, REQ_SCAN_QR)
            }
        }

        @JavascriptInterface
        fun pickQrImage() {
            runOnUiThread { launchSafeQrImagePicker() }
        }

        @JavascriptInterface
        fun pickTorrentFile() {
            runOnUiThread { launchSafeTorrentPicker() }
        }

        @JavascriptInterface
        fun pickDownloadFolder() {
            runOnUiThread { launchSafeFolderPicker() }
        }

        @JavascriptInterface
        fun onAction(action: String) {
            runOnUiThread {
                when (action.trim().lowercase(Locale.ROOT)) {
                    "pick_torrent" -> launchSafeTorrentPicker()
                    "pick_qr" -> launchSafeQrImagePicker()
                    "pick_folder" -> launchSafeFolderPicker()
                    "scan_qr" -> scanQr()
                    "exit" -> exitApp()
                }
            }
        }

        @JavascriptInterface
        fun copyText(text: String) {
            runOnUiThread {
                val cm = getSystemService(Context.CLIPBOARD_SERVICE) as? ClipboardManager
                cm?.setPrimaryClip(ClipData.newPlainText("STORM TORRENT", text))
            }
        }

        @JavascriptInterface
        fun openUrl(url: String) {
            if (!url.startsWith("https://") && !url.startsWith("http://")) return
            runOnUiThread {
                runCatching { startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(url))) }
            }
        }

        @JavascriptInterface
        fun shareOrOpenFile(path: String, mime: String) {
            runOnUiThread {
                val f = File(path)
                if (!f.exists()) return@runOnUiThread
                val uri = StormTorrentFileProvider.getUriForFile(this@MainActivity, f)
                val resolvedMime = mime.ifBlank { StormTorrentFileProvider.mimeForName(f.name) }
                val viewIntent = Intent(Intent.ACTION_VIEW).apply {
                    setDataAndType(uri, resolvedMime)
                    addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_ACTIVITY_NEW_TASK)
                }
                if (runCatching { startActivity(viewIntent) }.isFailure) {
                    val share = Intent(Intent.ACTION_SEND).apply {
                        type = resolvedMime
                        putExtra(Intent.EXTRA_STREAM, uri)
                        addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
                    }
                    runCatching { startActivity(Intent.createChooser(share, "STORM TORRENT")) }
                }
            }
        }

        @JavascriptInterface
        fun installApk(path: String) {
            runOnUiThread {
                val f = File(path)
                if (!f.exists()) return@runOnUiThread
                if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O && !packageManager.canRequestPackageInstalls()) {
                    val perm = Intent(Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES, Uri.parse("package:$packageName"))
                    runCatching { startActivity(perm) }
                    return@runOnUiThread
                }
                val uri = StormTorrentFileProvider.getUriForFile(this@MainActivity, f)
                val install = Intent(Intent.ACTION_VIEW).apply {
                    setDataAndType(uri, "application/vnd.android.package-archive")
                    addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_ACTIVITY_NEW_TASK)
                }
                runCatching { startActivity(install) }
            }
        }

        @JavascriptInterface
        fun confirmExit() {
            exitApp()
        }

        @JavascriptInterface
        fun exitApp() {
            runOnUiThread {
                foregroundActive = false
                TorrentForegroundService.setActive(this@MainActivity, false, "")
                releaseMulticastLock()
                runCatching { RustCore.stopServer() }
                    .onFailure { e -> Log.d("StormTorrent", "stopServer exitApp: ${e.message}") }
                finishAffinity()
            }
        }

        @JavascriptInterface
        fun setForegroundActive(active: Boolean, text: String) {
            foregroundActive = active
            runOnUiThread {
                TorrentForegroundService.setActive(this@MainActivity, active, text)
            }
        }

        @JavascriptInterface
        fun haptic() {
            runOnUiThread {
                webView.performHapticFeedback(HapticFeedbackConstants.VIRTUAL_KEY)
            }
        }

        @JavascriptInterface
        fun getDownloadDir(): String {
            val fromRust = runCatching { RustCore.getDownloadDir() }.getOrNull()
            if (!fromRust.isNullOrBlank()) return fromRust
            return File(activeDataDir(), "Downloads").also { it.mkdirs() }.absolutePath
        }

        @JavascriptInterface
        fun hasStoragePermission(): Boolean = hasAllFilesAccess()

        @JavascriptInterface
        fun requestStoragePermission() {
            runOnUiThread { openAllFilesSettings() }
        }

        @JavascriptInterface
        fun pulseMulticastLock(durationMs: Int) {
            runOnUiThread {
                acquireMulticastLockBriefly(durationMs.toLong())
            }
        }
    }
}
