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
import android.graphics.PorterDuff
import android.graphics.PorterDuffXfermode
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
import java.util.concurrent.atomic.AtomicBoolean
import kotlin.concurrent.thread

class QrScannerActivity : Activity() {

    companion object {
        const val EXTRA_QR_TEXT = "qr_text"
        private const val REQ_CAMERA = 3101
        private const val REQ_PICK_IMAGE = 3102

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
            } catch (_: Exception) {
                null
            }
        }
    }

    private lateinit var textureView: TextureView
    private lateinit var overlayView: ScannerOverlayView
    private lateinit var statusLabel: TextView
    private lateinit var torchBtn: Button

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
    private val yuvReader = createQrReader()

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)

        window.statusBarColor = Color.TRANSPARENT
        window.navigationBarColor = Color.TRANSPARENT

        val root = FrameLayout(this).apply {
            setBackgroundColor(Color.parseColor("#060918"))
        }

        textureView = TextureView(this)
        root.addView(
            textureView,
            FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.MATCH_PARENT
            )
        )

        overlayView = ScannerOverlayView(this)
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
            setPadding(dp(20), dp(38), dp(20), dp(12))
        }
        val titleView = TextView(this).apply {
            text = "STORM TORRENT"
            setTextColor(Color.parseColor("#00F0FF"))
            setTextSize(TypedValue.COMPLEX_UNIT_SP, 16f)
            typeface = Typeface.create("sans-serif-medium", Typeface.BOLD)
            letterSpacing = 0.08f
            gravity = Gravity.CENTER
        }
        statusLabel = TextView(this).apply {
            text = "Scan QR code"
            setTextColor(Color.parseColor("#E2E8F0"))
            setTextSize(TypedValue.COMPLEX_UNIT_SP, 14f)
            gravity = Gravity.CENTER
            setPadding(0, dp(4), 0, 0)
        }
        topBar.addView(titleView)
        topBar.addView(statusLabel)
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
            setPadding(dp(16), dp(16), dp(16), dp(34))
        }

        torchBtn = makeActionButton("Torch", "#00F0FF") {
            toggleTorch()
        }
        val galleryBtn = makeActionButton("Gallery", "#38BDF8") {
            val pick = Intent(Intent.ACTION_OPEN_DOCUMENT).apply {
                addCategory(Intent.CATEGORY_OPENABLE)
                type = "image/*"
            }
            try {
                startActivityForResult(pick, REQ_PICK_IMAGE)
            } catch (_: Throwable) {
                val fallback = Intent(Intent.ACTION_GET_CONTENT).apply {
                    addCategory(Intent.CATEGORY_OPENABLE)
                    type = "image/*"
                }
                runCatching { startActivityForResult(Intent.createChooser(fallback, "Gallery"), REQ_PICK_IMAGE) }
                    .onFailure { Toast.makeText(this, "No file picker available on device", Toast.LENGTH_SHORT).show() }
            }
        }
        val cancelBtn = makeActionButton("Cancel", "#DF3BFF") {
            setResult(RESULT_CANCELED)
            finish()
        }

        val btnLp = LinearLayout.LayoutParams(0, dp(46), 1f).apply {
            setMargins(dp(6), 0, dp(6), 0)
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

        setContentView(root)
        applyImmersiveFullscreen()
        window.decorView.post { if (!isFinishing && !isDestroyed) applyImmersiveFullscreen() }
    }

    private fun makeActionButton(label: String, strokeHex: String, onClick: () -> Unit): Button {
        val bg = GradientDrawable().apply {
            setColor(Color.parseColor("#CC0A1024"))
            cornerRadius = dp(12).toFloat()
            setStroke(dp(1), Color.parseColor(strokeHex))
        }
        return Button(this).apply {
            text = label
            isAllCaps = false
            setTextColor(Color.parseColor("#F8FAFC"))
            setTextSize(TypedValue.COMPLEX_UNIT_SP, 14f)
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
            statusLabel.text = "Camera unavailable - choose image from Gallery"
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
                statusLabel.text = "Camera unavailable - choose image from Gallery"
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
                        Toast.makeText(this, "QR code not found in image", Toast.LENGTH_SHORT).show()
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
        override fun onSurfaceTextureUpdated(surface: SurfaceTexture) {}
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
        }
    }

    private fun startPreviewSession(camera: CameraDevice) {
        val st = textureView.surfaceTexture ?: return
        val reader = imageReader ?: return
        st.setDefaultBufferSize(previewSize.width, previewSize.height)
        runCatching { previewSurface?.release() }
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
                    if (cameraDevice == null) return
                    captureSession = session
                    runCatching {
                        session.setRepeatingRequest(builder.build(), null, bgHandler)
                    }
                }

                override fun onConfigureFailed(session: CameraCaptureSession) {}
            },
            bgHandler
        )
    }

    private fun toggleTorch() {
        if (!hasFlash) return
        torchEnabled = !torchEnabled
        torchBtn.text = if (torchEnabled) "Torch: ON" else "Torch"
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
        torchEnabled = false
        runCatching { captureSession?.stopRepeating() }
        runCatching { captureSession?.abortCaptures() }
        runCatching { captureSession?.close() }
        captureSession = null
        runCatching { cameraDevice?.close() }
        cameraDevice = null
        runCatching { imageReader?.close() }
        imageReader = null
        runCatching { previewSurface?.release() }
        previewSurface = null
        previewRequestBuilder = null
    }

    private fun configureTransform(viewW: Int, viewH: Int) {
        if (viewW <= 0 || viewH <= 0) return
        val matrix = Matrix()
        val bufW = previewSize.height.toFloat()
        val bufH = previewSize.width.toFloat()
        val scale = maxOf(viewW / bufW, viewH / bufH)
        val sx = (bufW * scale) / viewW
        val sy = (bufH * scale) / viewH
        matrix.setScale(sx, sy, viewW / 2f, viewH / 2f)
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
    }

    private fun dp(v: Int): Int = (v * resources.displayMetrics.density).toInt()

    private class ScannerOverlayView(context: Context) : View(context) {
        private val dimPaint = Paint().apply {
            color = Color.parseColor("#99060918")
            style = Paint.Style.FILL
        }
        private val clearPaint = Paint().apply {
            xfermode = PorterDuffXfermode(PorterDuff.Mode.CLEAR)
        }
        private val framePaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
            color = Color.parseColor("#00F0FF")
            style = Paint.Style.STROKE
            strokeWidth = 6f * context.resources.displayMetrics.density
            strokeCap = Paint.Cap.ROUND
        }
        private val subtlePaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
            color = Color.parseColor("#4400F0FF")
            style = Paint.Style.STROKE
            strokeWidth = 1.5f * context.resources.displayMetrics.density
        }
        private val boxRect = RectF()

        init {
            setLayerType(LAYER_TYPE_SOFTWARE, null)
        }

        override fun onDraw(canvas: Canvas) {
            super.onDraw(canvas)
            val size = minOf(width, height) * 0.66f
            val left = (width - size) / 2f
            val top = (height - size) / 2f - height * 0.04f
            boxRect.set(left, top, left + size, top + size)

            canvas.drawRect(0f, 0f, width.toFloat(), height.toFloat(), dimPaint)
            val radius = 16f * resources.displayMetrics.density
            canvas.drawRoundRect(boxRect, radius, radius, clearPaint)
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
