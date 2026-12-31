package com.storm.torrent

import android.Manifest
import android.app.Activity
import android.content.ContentResolver
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.ImageFormat
import android.graphics.Matrix
import android.graphics.Paint
import android.graphics.Path
import android.graphics.RectF
import android.graphics.SurfaceTexture
import android.graphics.Typeface
import android.graphics.drawable.GradientDrawable
import android.hardware.camera2.CameraCaptureSession
import android.hardware.camera2.CameraCharacteristics
import android.hardware.camera2.CameraDevice
import android.hardware.camera2.CameraManager
import android.hardware.camera2.CaptureRequest
import android.media.Image
import android.media.ImageReader
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.os.Handler
import android.os.HandlerThread
import android.util.Size
import android.util.TypedValue
import android.view.Gravity
import android.view.Surface
import android.view.TextureView
import android.view.View
import android.view.ViewGroup
import android.view.WindowInsets
import android.view.WindowInsetsController
import android.view.WindowManager
import android.widget.Button
import android.widget.FrameLayout
import android.widget.LinearLayout
import android.widget.TextView
import android.widget.Toast
import com.google.zxing.BarcodeFormat
import com.google.zxing.BinaryBitmap
import com.google.zxing.DecodeHintType
import com.google.zxing.MultiFormatReader
import com.google.zxing.PlanarYUVLuminanceSource
import com.google.zxing.RGBLuminanceSource
import com.google.zxing.common.GlobalHistogramBinarizer
import com.google.zxing.common.HybridBinarizer
import java.util.EnumMap
import java.util.Locale
import java.util.concurrent.atomic.AtomicBoolean
import kotlin.concurrent.thread

class QrScannerActivity : Activity() {

    companion object {
        const val EXTRA_QR_TEXT = "qr_text"
        const val EXTRA_THEME = "storm_theme"
        const val EXTRA_ACCENT = "storm_accent"
        const val EXTRA_LANG = "storm_lang"
        private const val REQ_CAMERA = 3101
        private const val REQ_PICK_IMAGE = 3102

        private data class MonolithPalette(
            val bg: Int,
            val surface: Int,
            val fg: Int,
            val border: Int,
            val scrim: Int,
            val accent: Int
        )

        private data class QrStrings(
            val scanPrompt: String,
            val torchOff: String,
            val torchOn: String,
            val gallery: String,
            val cancel: String,
            val cameraUnavailable: String,
            val qrNotFound: String,
            val noFilePicker: String
        )

        private fun resolvePalette(rawTheme: String?, rawAccent: String?): MonolithPalette {
            val t = MainActivity.normalizeMonolithTheme(rawTheme)
            val accent = try {
                val hex = rawAccent?.trim() ?: "#8B5CF6"
                if (Regex("^#[0-9a-fA-F]{6}$").matches(hex)) Color.parseColor(hex) else Color.parseColor("#8B5CF6")
            } catch (e: Exception) {
                android.util.Log.d("StormTorrent", e.message ?: "accent parse fallback")
                Color.parseColor("#8B5CF6")
            }
            val bg = MainActivity.resolveMonolithBgColor(t)
            val isLight = t == "day" || t == "dream" || t == "elements" || t == "city"
            val surface = if (isLight) {
                when (t) {
                    "dream" -> Color.parseColor("#E6F7EEFF")
                    "elements" -> Color.parseColor("#E6FCFBF7")
                    "city" -> Color.parseColor("#E6D3DCE7")
                    else -> Color.parseColor("#E6FFFFFF")
                }
            } else {
                when (t) {
                    "midnight" -> Color.parseColor("#E018163E")
                    "gothic" -> Color.parseColor("#E021172B")
                    "energy" -> Color.parseColor("#E015273E")
                    "blade" -> Color.parseColor("#E01F252D")
                    "electro" -> Color.parseColor("#E0102D47")
                    "fantasy" -> Color.parseColor("#E0251C45")
                    "cyberpunk_2077" -> Color.parseColor("#E01D0C14")
                    "warhammer_40k" -> Color.parseColor("#E01F1613")
                    else -> Color.parseColor("#E012161F")
                }
            }
            val fg = if (isLight) Color.BLACK else Color.WHITE
            val border = if (isLight) Color.parseColor("#470F172A") else Color.parseColor("#52FFFFFF")
            val scrim = if (isLight) Color.parseColor("#660F172A") else Color.parseColor("#9906070A")
            return MonolithPalette(bg = bg, surface = surface, fg = fg, border = border, scrim = scrim, accent = accent)
        }

        private fun resolveStrings(rawLang: String?): QrStrings {
            val base = (rawLang ?: Locale.getDefault().language).trim().lowercase(Locale.ROOT).substringBefore("-")
            return when (base) {
                "ru" -> QrStrings("Сканирование QR-кода", "Фонарик", "Фонарик: ВКЛ", "Галерея", "Отмена", "Камера недоступна - выберите изображение из галереи", "QR-код не найден на изображении", "На устройстве нет выбора файлов")
                "uk" -> QrStrings("Сканування QR-коду", "Ліхтарик", "Ліхтарик: УВІМК", "Галерея", "Скасувати", "Камера недоступна - оберіть зображення з галереї", "QR-код не знайдено на зображенні", "На пристрої немає вибору файлів")
                "be" -> QrStrings("Сканіраванне QR-кода", "Ліхтарык", "Ліхтарык: УКЛ", "Галерэя", "Адмена", "Камера недаступная - выберыце выяву з галерэі", "QR-код не знойдзены на выяве", "На прыладзе няма выбару файлаў")
                "de" -> QrStrings("QR-Code scannen", "Lampe", "Lampe: AN", "Galerie", "Abbrechen", "Kamera nicht verfuegbar - Bild aus Galerie waehlen", "Kein QR-Code im Bild gefunden", "Kein Dateiauswahldialog verfuegbar")
                "es" -> QrStrings("Escanear codigo QR", "Linterna", "Linterna: ON", "Galeria", "Cancelar", "Camara no disponible - elige imagen de la galeria", "No se encontro codigo QR en la imagen", "No hay selector de archivos disponible")
                "fr" -> QrStrings("Scanner le code QR", "Torche", "Torche: ON", "Galerie", "Annuler", "Camera indisponible - choisissez une image", "Code QR introuvable dans l'image", "Aucun selecteur de fichiers disponible")
                "it" -> QrStrings("Scansiona codice QR", "Torcia", "Torcia: ON", "Galleria", "Annulla", "Fotocamera non disponibile - scegli dalla galleria", "Codice QR non trovato nell'immagine", "Nessun selettore file disponibile")
                "pt" -> QrStrings("Ler codigo QR", "Lanterna", "Lanterna: ON", "Galeria", "Cancelar", "Camera indisponivel - escolha imagem da galeria", "Codigo QR nao encontrado na imagem", "Nenhum seletor de arquivos disponivel")
                "vi" -> QrStrings("Quet ma QR", "Den pin", "Den pin: BAT", "Thu vien", "Huy", "Khong co camera - chon anh tu thu vien", "Khong tim thay ma QR trong anh", "Khong co trinh chon tep tren thiet bi")
                "ur" -> QrStrings("QR کوڈ اسکین کریں", "ٹارچ", "ٹارچ: آن", "گیلری", "منسوخ کریں", "کیمرہ دستیاب نہیں - گیلری سے تصویر منتخب کریں", "تصویر میں QR کوڈ نہیں ملا", "آلے پر فائل پکر دستیاب نہیں ہے")
                "ar" -> QrStrings("مسح رمز QR", "المصباح", "المصباح: مفعل", "المعرض", "إلغاء", "الكاميرا غير متاحة - اختر صورة من المعرض", "لم يتم العثور على رمز QR في الصورة", "لا يوجد منتقي ملفات على الجهاز")
                "hi" -> QrStrings("QR कोड स्कैन करें", "टॉर्च", "टॉर्च: चालू", "गैलरी", "रद्द करें", "कैमरा अनुपलब्ध - गैलरी से छवि चुनें", "छवि में QR कोड नहीं मिला", "डिवाइस पर फ़ाइल पिकर उपलब्ध नहीं है")
                "bn" -> QrStrings("QR কোড স্ক্যান করুন", "টর্চ", "টর্চ: চালু", "গ্যালারি", "বাতিল", "ক্যামেরা উপলব্ধ নয় - গ্যালারি থেকে ছবি বাছুন", "ছবিতে QR কোড পাওয়া যায়নি", "ডিভাইসে ফাইল পিকার নেই")
                "ja" -> QrStrings("QRコードをスキャン", "ライト", "ライト: ON", "ギャラリー", "キャンセル", "カメラを使用できません - ギャラリーから選択してください", "画像内にQRコードが見つかりません", "ファイルピッカーが利用できません")
                "zh" -> QrStrings("扫描二维码", "手电筒", "手电筒: 开", "相册", "取消", "相机不可用 - 请从相册选择图片", "图片中未找到二维码", "设备无可用文件选择器")
                else -> QrStrings("Scan QR code", "Torch", "Torch: ON", "Gallery", "Cancel", "Camera unavailable - choose image from Gallery", "QR code not found in image", "No file picker available on device")
            }
        }

        private fun createQrReader(): MultiFormatReader {
            val hints = EnumMap<DecodeHintType, Any>(DecodeHintType::class.java).apply {
                put(DecodeHintType.POSSIBLE_FORMATS, listOf(BarcodeFormat.QR_CODE))
                put(DecodeHintType.TRY_HARDER, true)
                put(DecodeHintType.CHARACTER_SET, "UTF-8")
            }
            return MultiFormatReader().apply { setHints(hints) }
        }

        fun decodeQrFromBitmap(bmp: Bitmap): String? {
            val w = bmp.width
            val h = bmp.height
            if (w <= 0 || h <= 0) return null
            val pixels = IntArray(w * h)
            bmp.getPixels(pixels, 0, w, 0, 0, w, h)
            val source = RGBLuminanceSource(w, h, pixels)
            val reader = createQrReader()
            val candidates = listOf(
                BinaryBitmap(HybridBinarizer(source)),
                BinaryBitmap(GlobalHistogramBinarizer(source)),
                BinaryBitmap(HybridBinarizer(source.invert()))
            )
            for (bb in candidates) {
                try {
                    val res = reader.decodeWithState(bb)
                    if (!res.text.isNullOrBlank()) return res.text
                } catch (e: Exception) { android.util.Log.d("StormTorrent", e.message ?: "ignored") } finally {
                    reader.reset()
                }
            }
            return null
        }

        fun decodeQrFromUri(resolver: ContentResolver, uri: Uri): String? {
            return try {
                val boundsOpts = BitmapFactory.Options().apply { inJustDecodeBounds = true }
                resolver.openInputStream(uri)?.use { BitmapFactory.decodeStream(it, null, boundsOpts) }
                val maxDim = maxOf(boundsOpts.outWidth, boundsOpts.outHeight)
                var sample = 1
                while (maxDim / sample > 1600) {
                    sample *= 2
                }
                val opts = BitmapFactory.Options().apply {
                    inSampleSize = sample
                    inPreferredConfig = Bitmap.Config.ARGB_8888
                }
                val bmp = resolver.openInputStream(uri)?.use { BitmapFactory.decodeStream(it, null, opts) }
                    ?: return null
                try {
                    decodeQrFromBitmap(bmp)
                } finally {
                    bmp.recycle()
                }
            } catch (e: Exception) {
                android.util.Log.d("StormTorrent", e.message ?: "qr uri decode error")
                null
            }
        }
    }

    private lateinit var textureView: TextureView
    private lateinit var overlayView: ScannerOverlayView
    private lateinit var statusLabel: TextView
    private lateinit var torchBtn: Button
    private lateinit var palette: MonolithPalette
    private lateinit var strings: QrStrings

    private var cameraId: String? = null
    private var hasFlash: Boolean = false
    private var torchEnabled: Boolean = false
    private var previewSize: Size = Size(1280, 720)
    private var cameraDevice: CameraDevice? = null
    private var captureSession: CameraCaptureSession? = null
    private var previewRequestBuilder: CaptureRequest.Builder? = null
    private var previewSurface: Surface? = null
    private var cameraPermRequested: Boolean = false
    private var imageReader: ImageReader? = null
    private var bgThread: HandlerThread? = null
    private var bgHandler: Handler? = null
    private val qrFound = AtomicBoolean(false)
    private val decodingFrame = AtomicBoolean(false)
    private val isCameraActive = AtomicBoolean(false)
    private val yuvReader = createQrReader()

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)

        window.statusBarColor = Color.TRANSPARENT
        window.navigationBarColor = Color.TRANSPARENT

        palette = resolvePalette(
            intent?.getStringExtra(EXTRA_THEME),
            intent?.getStringExtra(EXTRA_ACCENT)
        )
        strings = resolveStrings(intent?.getStringExtra(EXTRA_LANG))

        val root = FrameLayout(this).apply {
            setBackgroundColor(palette.bg)
        }

        textureView = TextureView(this)
        root.addView(
            textureView,
            FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.MATCH_PARENT
            )
        )

        overlayView = ScannerOverlayView(this, palette.scrim, palette.accent)
        root.addView(
            overlayView,
            FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.MATCH_PARENT
            )
        )

        val topBar = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            gravity = Gravity.CENTER_HORIZONTAL
            setPadding(dp(20), dp(28), dp(20), dp(12))
        }
        val topCard = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            gravity = Gravity.CENTER_HORIZONTAL
            setPadding(dp(18), dp(10), dp(18), dp(10))
            background = GradientDrawable().apply {
                setColor(palette.surface)
                cornerRadius = dp(6).toFloat()
                setStroke(dp(1), palette.border)
            }
        }
        val titleView = TextView(this).apply {
            text = "STORM TORRENT"
            setTextColor(palette.accent)
            setTextSize(TypedValue.COMPLEX_UNIT_SP, 16f)
            typeface = Typeface.create("sans-serif-medium", Typeface.BOLD)
            letterSpacing = 0.08f
            gravity = Gravity.CENTER
        }
        statusLabel = TextView(this).apply {
            text = strings.scanPrompt
            setTextColor(palette.fg)
            setTextSize(TypedValue.COMPLEX_UNIT_SP, 13.5f)
            gravity = Gravity.CENTER
            setPadding(0, dp(4), 0, 0)
        }
        topCard.addView(titleView)
        topCard.addView(statusLabel)
        topBar.addView(topCard)
        root.addView(
            topBar,
            FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.WRAP_CONTENT,
                Gravity.TOP
            )
        )

        val bottomBar = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER
            setPadding(dp(16), dp(14), dp(16), dp(28))
        }

        torchBtn = makeActionButton(strings.torchOff, palette.accent) {
            toggleTorch()
        }
        val galleryBtn = makeActionButton(strings.gallery, palette.border) {
            val pick = Intent(Intent.ACTION_OPEN_DOCUMENT).apply {
                addCategory(Intent.CATEGORY_OPENABLE)
                type = "image/*"
            }
            try {
                startActivityForResult(pick, REQ_PICK_IMAGE)
            } catch (e: Throwable) {
                android.util.Log.d("StormTorrent", e.message ?: "open document fallback")
                val fallback = Intent(Intent.ACTION_GET_CONTENT).apply {
                    addCategory(Intent.CATEGORY_OPENABLE)
                    type = "image/*"
                }
                runCatching { startActivityForResult(Intent.createChooser(fallback, strings.gallery), REQ_PICK_IMAGE) }
                    .onFailure { Toast.makeText(this, strings.noFilePicker, Toast.LENGTH_SHORT).show() }
            }
        }
        val cancelBtn = makeActionButton(strings.cancel, Color.parseColor("#DC2626")) {
            setResult(RESULT_CANCELED)
            finish()
        }

        val btnLp = LinearLayout.LayoutParams(0, dp(44), 1f).apply {
            setMargins(dp(5), 0, dp(5), 0)
        }
        bottomBar.addView(torchBtn, btnLp)
        bottomBar.addView(galleryBtn, LinearLayout.LayoutParams(btnLp))
        bottomBar.addView(cancelBtn, LinearLayout.LayoutParams(btnLp))

        root.addView(
            bottomBar,
            FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.WRAP_CONTENT,
                Gravity.BOTTOM
            )
        )

        root.setOnApplyWindowInsetsListener { _, insets ->
            val topInset: Int
            val botInset: Int
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
                val sb = insets.getInsets(WindowInsets.Type.systemBars() or WindowInsets.Type.displayCutout())
                topInset = sb.top
                botInset = sb.bottom
            } else {
                @Suppress("DEPRECATION")
                topInset = insets.systemWindowInsetTop
                @Suppress("DEPRECATION")
                botInset = insets.systemWindowInsetBottom
            }
            topBar.setPadding(dp(16), topInset + dp(14), dp(16), dp(10))
            bottomBar.setPadding(dp(14), dp(12), dp(14), botInset + dp(18))
            insets
        }

        setContentView(root)
        applyImmersiveFullscreen()
        window.decorView.post { if (!isFinishing && !isDestroyed) applyImmersiveFullscreen() }
    }

    private fun makeActionButton(label: String, strokeColor: Int, onClick: () -> Unit): Button {
        val bg = GradientDrawable().apply {
            setColor(palette.surface)
            cornerRadius = dp(6).toFloat()
            setStroke(dp(1), strokeColor)
        }
        return Button(this).apply {
            text = label
            isAllCaps = false
            setTextColor(palette.fg)
            setTextSize(TypedValue.COMPLEX_UNIT_SP, 13.5f)
            typeface = Typeface.create("sans-serif-medium", Typeface.BOLD)
            background = bg
            setPadding(dp(10), dp(6), dp(10), dp(6))
            setOnClickListener { onClick() }
        }
    }

    override fun onResume() {
        super.onResume()
        startBgThread()
        applyImmersiveFullscreen()
        if (hasCameraPermission()) {
            if (textureView.isAvailable) {
                openCamera()
            } else {
                textureView.surfaceTextureListener = surfaceListener
            }
        } else if (!cameraPermRequested) {
            cameraPermRequested = true
            requestPermissions(arrayOf(Manifest.permission.CAMERA), REQ_CAMERA)
        } else {
            statusLabel.text = strings.cameraUnavailable
        }
    }

    override fun onPause() {
        closeCamera()
        stopBgThread()
        super.onPause()
    }

    override fun onRequestPermissionsResult(
        requestCode: Int,
        permissions: Array<out String>,
        grantResults: IntArray
    ) {
        super.onRequestPermissionsResult(requestCode, permissions, grantResults)
        if (requestCode == REQ_CAMERA) {
            if (grantResults.isNotEmpty() && grantResults[0] == PackageManager.PERMISSION_GRANTED) {
                if (textureView.isAvailable) {
                    openCamera()
                } else {
                    textureView.surfaceTextureListener = surfaceListener
                }
            } else {
                statusLabel.text = strings.cameraUnavailable
            }
        }
    }

    @Deprecated("Legacy activity result API without AndroidX")
    override fun onActivityResult(requestCode: Int, resultCode: Int, data: Intent?) {
        super.onActivityResult(requestCode, resultCode, data)
        if (requestCode == REQ_PICK_IMAGE && resultCode == RESULT_OK && data?.data != null) {
            val uri = data.data ?: return
            thread {
                val decoded = decodeQrFromUri(contentResolver, uri)
                runOnUiThread {
                    if (!decoded.isNullOrBlank()) {
                        deliverAndFinish(decoded)
                    } else {
                        Toast.makeText(this, strings.qrNotFound, Toast.LENGTH_SHORT).show()
                    }
                }
            }
        }
    }

    private val surfaceListener = object : TextureView.SurfaceTextureListener {
        override fun onSurfaceTextureAvailable(surface: SurfaceTexture, width: Int, height: Int) {
            configureTransform(width, height)
            if (hasCameraPermission()) {
                openCamera()
            }
        }

        override fun onSurfaceTextureSizeChanged(surface: SurfaceTexture, width: Int, height: Int) {
            configureTransform(width, height)
        }

        override fun onSurfaceTextureDestroyed(surface: SurfaceTexture): Boolean = true
        override fun onSurfaceTextureUpdated(surface: SurfaceTexture) {
            // Frame handled via ImageReader callback
        }
    }

    private fun hasCameraPermission(): Boolean {
        return checkSelfPermission(Manifest.permission.CAMERA) == PackageManager.PERMISSION_GRANTED
    }

    private fun startBgThread() {
        if (bgThread != null) return
        bgThread = HandlerThread("StormQrCamera").apply { start() }
        bgHandler = Handler(bgThread!!.looper)
    }

    private fun stopBgThread() {
        bgThread?.quitSafely()
        runCatching { bgThread?.join(500) }
        bgThread = null
        bgHandler = null
    }

    private fun pickBackCamera(cm: CameraManager): String? {
        for (id in cm.cameraIdList) {
            val chars = cm.getCameraCharacteristics(id)
            val facing = chars.get(CameraCharacteristics.LENS_FACING)
            if (facing == CameraCharacteristics.LENS_FACING_BACK) {
                hasFlash = chars.get(CameraCharacteristics.FLASH_INFO_AVAILABLE) == true
                val map = chars.get(CameraCharacteristics.SCALER_STREAM_CONFIGURATION_MAP)
                val sizes = map?.getOutputSizes(SurfaceTexture::class.java)
                if (!sizes.isNullOrEmpty()) {
                    previewSize = sizes
                        .filter { it.width in 640..1920 && it.height in 480..1080 }
                        .minByOrNull { kotlin.math.abs(it.width * it.height - 1280 * 720) }
                        ?: sizes[0]
                }
                return id
            }
        }
        return cm.cameraIdList.firstOrNull()
    }

    private fun openCamera() {
        if (!hasCameraPermission() || cameraDevice != null) return
        isCameraActive.set(true)
        val cm = getSystemService(Context.CAMERA_SERVICE) as? CameraManager ?: return
        val cid = runCatching { pickBackCamera(cm) }.getOrNull() ?: return
        cameraId = cid
        runOnUiThread {
            torchBtn.visibility = if (hasFlash) View.VISIBLE else View.GONE
            if (textureView.width > 0 && textureView.height > 0) {
                configureTransform(textureView.width, textureView.height)
            }
        }

        val readerW = previewSize.width.coerceAtMost(1280)
        val readerH = previewSize.height.coerceAtMost(720)
        imageReader = ImageReader.newInstance(readerW, readerH, ImageFormat.YUV_420_888, 2).apply {
            setOnImageAvailableListener({ reader ->
                val img = reader.acquireLatestImage() ?: return@setOnImageAvailableListener
                if (qrFound.get() || !decodingFrame.compareAndSet(false, true)) {
                    img.close()
                    return@setOnImageAvailableListener
                }
                try {
                    val decoded = decodeYuvImage(img)
                    if (!decoded.isNullOrBlank() && qrFound.compareAndSet(false, true)) {
                        runOnUiThread { deliverAndFinish(decoded) }
                    }
                } finally {
                    img.close()
                    decodingFrame.set(false)
                }
            }, bgHandler)
        }

        runCatching {
            cm.openCamera(cid, object : CameraDevice.StateCallback() {
                override fun onOpened(camera: CameraDevice) {
                    if (!isCameraActive.get() || isFinishing || isDestroyed) {
                        runCatching { camera.close() }.onFailure { e ->
                            android.util.Log.d("StormTorrent", "late camera close: ${e.message}")
                        }
                        return
                    }
                    cameraDevice = camera
                    startPreviewSession(camera)
                }

                override fun onDisconnected(camera: CameraDevice) {
                    camera.close()
                    cameraDevice = null
                }

                override fun onError(camera: CameraDevice, error: Int) {
                    camera.close()
                    cameraDevice = null
                }
            }, bgHandler)
        }.onFailure { e ->
            android.util.Log.w("StormTorrent", "openCamera failed: ${e.message}")
        }
    }

    private fun startPreviewSession(camera: CameraDevice) {
        if (!isCameraActive.get()) return
        val st = textureView.surfaceTexture ?: return
        val reader = imageReader ?: return
        st.setDefaultBufferSize(previewSize.width, previewSize.height)
        runCatching { previewSurface?.release() }
            .onFailure { e -> android.util.Log.d("StormTorrent", "release prev surface: ${e.message}") }
        val surface = Surface(st)
        previewSurface = surface
        val previewSurface = surface

        val builder = runCatching {
            camera.createCaptureRequest(CameraDevice.TEMPLATE_PREVIEW)
        }.getOrNull() ?: return
        builder.addTarget(previewSurface)
        builder.addTarget(reader.surface)
        builder.set(CaptureRequest.CONTROL_AF_MODE, CaptureRequest.CONTROL_AF_MODE_CONTINUOUS_PICTURE)
        if (torchEnabled && hasFlash) {
            builder.set(CaptureRequest.FLASH_MODE, CaptureRequest.FLASH_MODE_TORCH)
        }
        previewRequestBuilder = builder

        @Suppress("DEPRECATION")
        camera.createCaptureSession(
            listOf(previewSurface, reader.surface),
            object : CameraCaptureSession.StateCallback() {
                override fun onConfigured(session: CameraCaptureSession) {
                    if (!isCameraActive.get() || cameraDevice == null) {
                        runCatching { session.close() }.onFailure { e ->
                            android.util.Log.d("StormTorrent", "late session close: ${e.message}")
                        }
                        return
                    }
                    captureSession = session
                    runCatching {
                        session.setRepeatingRequest(builder.build(), null, bgHandler)
                    }.onFailure { e ->
                        android.util.Log.d("StormTorrent", "setRepeatingRequest failed: ${e.message}")
                    }
                }

                override fun onConfigureFailed(session: CameraCaptureSession) {
                    android.util.Log.w("StormTorrent", "Camera capture session configure failed")
                }
            },
            bgHandler
        )
    }

    private fun toggleTorch() {
        if (!hasFlash) return
        torchEnabled = !torchEnabled
        torchBtn.text = if (torchEnabled) strings.torchOn else strings.torchOff
        val builder = previewRequestBuilder ?: return
        val session = captureSession ?: return
        builder.set(
            CaptureRequest.FLASH_MODE,
            if (torchEnabled) CaptureRequest.FLASH_MODE_TORCH else CaptureRequest.FLASH_MODE_OFF
        )
        runCatching {
            session.setRepeatingRequest(builder.build(), null, bgHandler)
        }
    }

    private fun closeCamera() {
        isCameraActive.set(false)
        torchEnabled = false
        runCatching { captureSession?.stopRepeating() }
            .onFailure { e -> android.util.Log.d("StormTorrent", "stopRepeating: ${e.message}") }
        runCatching { captureSession?.abortCaptures() }
            .onFailure { e -> android.util.Log.d("StormTorrent", "abortCaptures: ${e.message}") }
        runCatching { captureSession?.close() }
            .onFailure { e -> android.util.Log.d("StormTorrent", "session close: ${e.message}") }
        captureSession = null
        runCatching { cameraDevice?.close() }
            .onFailure { e -> android.util.Log.d("StormTorrent", "camera close: ${e.message}") }
        cameraDevice = null
        runCatching { imageReader?.close() }
            .onFailure { e -> android.util.Log.d("StormTorrent", "imageReader close: ${e.message}") }
        imageReader = null
        runCatching { previewSurface?.release() }
            .onFailure { e -> android.util.Log.d("StormTorrent", "surface release: ${e.message}") }
        previewSurface = null
        previewRequestBuilder = null
    }

    private fun configureTransform(viewW: Int, viewH: Int) {
        if (viewW <= 0 || viewH <= 0) return
        val rotation = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            display?.rotation ?: Surface.ROTATION_0
        } else {
            @Suppress("DEPRECATION")
            windowManager.defaultDisplay?.rotation ?: Surface.ROTATION_0
        }
        val matrix = Matrix()
        val viewRect = RectF(0f, 0f, viewW.toFloat(), viewH.toFloat())
        val centerX = viewRect.centerX()
        val centerY = viewRect.centerY()
        if (rotation == Surface.ROTATION_90 || rotation == Surface.ROTATION_270) {
            val bufRect = RectF(0f, 0f, previewSize.height.toFloat(), previewSize.width.toFloat())
            bufRect.offset(centerX - bufRect.centerX(), centerY - bufRect.centerY())
            matrix.setRectToRect(viewRect, bufRect, Matrix.ScaleToFit.FILL)
            val scale = maxOf(
                viewH.toFloat() / previewSize.height.toFloat(),
                viewW.toFloat() / previewSize.width.toFloat()
            )
            matrix.postScale(scale, scale, centerX, centerY)
            matrix.postRotate((90 * (rotation - 2)).toFloat(), centerX, centerY)
        } else {
            val bufW = previewSize.height.toFloat()
            val bufH = previewSize.width.toFloat()
            val scale = maxOf(viewW / bufW, viewH / bufH)
            val sx = (bufW * scale) / viewW
            val sy = (bufH * scale) / viewH
            matrix.setScale(sx, sy, centerX, centerY)
            if (rotation == Surface.ROTATION_180) {
                matrix.postRotate(180f, centerX, centerY)
            }
        }
        textureView.setTransform(matrix)
    }

    private fun decodeYuvImage(image: Image): String? {
        val plane = image.planes[0]
        val w = image.width
        val h = image.height
        val rowStride = plane.rowStride
        val buf = plane.buffer
        val yData = ByteArray(w * h)
        if (rowStride == w) {
            buf.get(yData, 0, w * h)
        } else {
            val rowBuf = ByteArray(rowStride)
            for (r in 0 until h) {
                val toRead = if (r == h - 1) minOf(rowStride, buf.remaining()) else rowStride
                buf.get(rowBuf, 0, toRead)
                System.arraycopy(rowBuf, 0, yData, r * w, w)
            }
        }
        val source = PlanarYUVLuminanceSource(yData, w, h, 0, 0, w, h, false)
        return tryDecodeLuminance(source) ?: run {
            // Try 90-degree rotated luminance for portrait orientation alignment
            val rot = ByteArray(w * h)
            for (y in 0 until h) {
                for (x in 0 until w) {
                    rot[x * h + (h - 1 - y)] = yData[y * w + x]
                }
            }
            tryDecodeLuminance(PlanarYUVLuminanceSource(rot, h, w, 0, 0, h, w, false))
        }
    }

    private fun tryDecodeLuminance(source: PlanarYUVLuminanceSource): String? {
        val attempts = listOf(
            BinaryBitmap(HybridBinarizer(source)),
            BinaryBitmap(GlobalHistogramBinarizer(source))
        )
        for (bb in attempts) {
            try {
                val res = yuvReader.decodeWithState(bb)
                if (!res.text.isNullOrBlank()) return res.text
            } catch (e: Exception) { android.util.Log.d("StormTorrent", e.message ?: "ignored") } finally {
                yuvReader.reset()
            }
        }
        return null
    }

    private fun deliverAndFinish(text: String) {
        val out = Intent().putExtra(EXTRA_QR_TEXT, text)
        setResult(RESULT_OK, out)
        finish()
    }

    private fun applyImmersiveFullscreen() {
        val decor = window.peekDecorView() ?: return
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
            }.onFailure { e -> android.util.Log.d("StormTorrent", "qr immersive insets: ${e.message}") }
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
        val light = MainActivity.isLightTheme(intent?.getStringExtra(EXTRA_THEME) ?: "midnight")
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            runCatching {
                val mask = WindowInsetsController.APPEARANCE_LIGHT_STATUS_BARS or
                    WindowInsetsController.APPEARANCE_LIGHT_NAVIGATION_BARS
                (decor.windowInsetsController ?: window.insetsController)
                    ?.setSystemBarsAppearance(if (light) mask else 0, mask)
            }.onFailure { e -> android.util.Log.d("StormTorrent", "qr bars appearance: ${e.message}") }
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

    private fun dp(v: Int): Int = (v * resources.displayMetrics.density).toInt()

    private class ScannerOverlayView(
        context: Context,
        scrimColor: Int,
        accentColor: Int
    ) : View(context) {
        private val dimPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
            color = scrimColor
            style = Paint.Style.FILL
        }
        private val framePaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
            color = accentColor
            style = Paint.Style.STROKE
            strokeWidth = 5f * context.resources.displayMetrics.density
            strokeCap = Paint.Cap.ROUND
        }
        private val subtlePaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
            color = Color.argb(90, Color.red(accentColor), Color.green(accentColor), Color.blue(accentColor))
            style = Paint.Style.STROKE
            strokeWidth = 1.5f * context.resources.displayMetrics.density
        }
        private val boxRect = RectF()
        private val cutoutPath = Path()

        override fun onDraw(canvas: Canvas) {
            super.onDraw(canvas)
            val size = minOf(width, height) * 0.66f
            val left = (width - size) / 2f
            val top = (height - size) / 2f - height * 0.04f
            boxRect.set(left, top, left + size, top + size)

            val radius = 8f * resources.displayMetrics.density
            cutoutPath.reset()
            cutoutPath.fillType = Path.FillType.EVEN_ODD
            cutoutPath.addRect(0f, 0f, width.toFloat(), height.toFloat(), Path.Direction.CW)
            cutoutPath.addRoundRect(boxRect, radius, radius, Path.Direction.CW)
            canvas.drawPath(cutoutPath, dimPaint)
            canvas.drawRoundRect(boxRect, radius, radius, subtlePaint)

            val len = size * 0.14f
            // Top-left
            canvas.drawLine(boxRect.left, boxRect.top + len, boxRect.left, boxRect.top, framePaint)
            canvas.drawLine(boxRect.left, boxRect.top, boxRect.left + len, boxRect.top, framePaint)
            // Top-right
            canvas.drawLine(boxRect.right - len, boxRect.top, boxRect.right, boxRect.top, framePaint)
            canvas.drawLine(boxRect.right, boxRect.top, boxRect.right, boxRect.top + len, framePaint)
            // Bottom-left
            canvas.drawLine(boxRect.left, boxRect.bottom - len, boxRect.left, boxRect.bottom, framePaint)
            canvas.drawLine(boxRect.left, boxRect.bottom, boxRect.left + len, boxRect.bottom, framePaint)
            // Bottom-right
            canvas.drawLine(boxRect.right - len, boxRect.bottom, boxRect.right, boxRect.bottom, framePaint)
            canvas.drawLine(boxRect.right, boxRect.bottom - len, boxRect.right, boxRect.bottom, framePaint)
        }
    }
}
