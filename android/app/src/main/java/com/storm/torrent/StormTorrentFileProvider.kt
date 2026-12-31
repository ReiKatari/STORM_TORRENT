package com.storm.torrent

import android.content.ContentProvider
import android.content.ContentValues
import android.content.Context
import android.database.Cursor
import android.database.MatrixCursor
import android.net.Uri
import android.os.Environment
import android.os.ParcelFileDescriptor
import android.provider.OpenableColumns
import java.io.File
import java.io.FileNotFoundException
import java.util.Locale

class StormTorrentFileProvider : ContentProvider() {

    companion object {
        private fun allowedRoots(context: Context): List<File> {
            val stormRoot = File(Environment.getExternalStorageDirectory(), "STORM TORRENT")
            return listOfNotNull(
                stormRoot,
                File(stormRoot, "Downloads"),
                Environment.getExternalStoragePublicDirectory(Environment.DIRECTORY_DOWNLOADS),
                File(context.filesDir, "storm_torrent_fallback"),
                File(context.filesDir, "exports"),
                context.cacheDir,
                context.externalCacheDir
            )
        }

        fun getUriForFile(context: Context, file: File): Uri {
            val authority = "${context.packageName}.provider"
            val rel = try {
                val roots = allowedRoots(context)
                val canon = file.canonicalPath
                var matched: String? = null
                for (root in roots) {
                    val rc = root.canonicalPath
                    if (canon.startsWith(rc + File.separator)) {
                        matched = canon.substring(rc.length + 1).replace(File.separatorChar, '/')
                        break
                    }
                }
                matched ?: file.name
            } catch (e: Exception) {
                android.util.Log.d("StormTorrent", "getUriForFile canonicalize failed: ${e.message}")
                file.name
            }
            val b = Uri.Builder()
                .scheme("content")
                .authority(authority)
                .appendPath("files")
            for (seg in rel.split('/')) {
                if (seg.isNotBlank() && seg != "." && seg != "..") {
                    b.appendPath(seg)
                }
            }
            return b.build()
        }

        private fun resolveFile(context: Context, uri: Uri): File? {
            val segs = uri.pathSegments.drop(1)
            if (segs.isEmpty()) return null
            for (s in segs) {
                if (s.isBlank() || s == "." || s == ".." || s.contains('/') || s.contains('\\')) return null
            }
            val rel = segs.joinToString(File.separator)
            val roots = allowedRoots(context)
            for (root in roots) {
                try {
                    val rc = root.canonicalPath
                    val cand = File(root, rel)
                    val cc = cand.canonicalPath
                    if (cc.startsWith(rc + File.separator) && cand.exists() && cand.isFile) {
                        return cand
                    }
                } catch (e: Exception) {
                    android.util.Log.d("StormTorrent", "resolveFile skipped root: ${e.message}")
                }
            }
            return null
        }

        fun mimeForName(name: String): String {
            val low = name.lowercase()
            return when {
                low.endsWith(".apk") -> "application/vnd.android.package-archive"
                low.endsWith(".torrent") -> "application/x-bittorrent"
                low.endsWith(".mp4") || low.endsWith(".m4v") -> "video/mp4"
                low.endsWith(".mkv") -> "video/x-matroska"
                low.endsWith(".webm") -> "video/webm"
                low.endsWith(".avi") -> "video/x-msvideo"
                low.endsWith(".mp3") -> "audio/mpeg"
                low.endsWith(".flac") -> "audio/flac"
                low.endsWith(".ogg") -> "audio/ogg"
                low.endsWith(".wav") -> "audio/wav"
                low.endsWith(".png") -> "image/png"
                low.endsWith(".jpg") || low.endsWith(".jpeg") -> "image/jpeg"
                low.endsWith(".webp") -> "image/webp"
                low.endsWith(".txt") || low.endsWith(".log") -> "text/plain"
                low.endsWith(".json") -> "application/json"
                low.endsWith(".zip") -> "application/zip"
                low.endsWith(".7z") -> "application/x-7z-compressed"
                low.endsWith(".rar") -> "application/vnd.rar"
                low.endsWith(".pdf") -> "application/pdf"
                else -> "application/octet-stream"
            }
        }
    }

    override fun onCreate(): Boolean = true

    override fun query(
        uri: Uri,
        projection: Array<out String>?,
        selection: String?,
        selectionArgs: Array<out String>?,
        sortOrder: String?
    ): Cursor {
        val ctx = context ?: return MatrixCursor(arrayOf(OpenableColumns.DISPLAY_NAME, OpenableColumns.SIZE))
        val file = resolveFile(ctx, uri)
        val cols = projection ?: arrayOf(OpenableColumns.DISPLAY_NAME, OpenableColumns.SIZE)
        val cursor = MatrixCursor(cols, 1)
        val row = cursor.newRow()
        for (col in cols) {
            when (col) {
                OpenableColumns.DISPLAY_NAME -> row.add(file?.name ?: uri.lastPathSegment ?: "file")
                OpenableColumns.SIZE -> row.add(file?.length() ?: 0L)
                else -> row.add(null)
            }
        }
        return cursor
    }

    override fun getType(uri: Uri): String = mimeForName(uri.lastPathSegment ?: "")

    override fun openFile(uri: Uri, mode: String): ParcelFileDescriptor {
        val normMode = mode.trim().lowercase(Locale.ROOT)
        if (normMode.isEmpty() || !normMode.contains('r') || normMode.any { it == 'w' || it == 'a' || it == 't' }) {
            throw SecurityException("Read-only file provider rejected mode: $mode")
        }
        val ctx = context ?: throw FileNotFoundException("No context")
        val file = resolveFile(ctx, uri) ?: throw FileNotFoundException("File not found: $uri")
        return ParcelFileDescriptor.open(file, ParcelFileDescriptor.MODE_READ_ONLY)
    }

    override fun insert(uri: Uri, values: ContentValues?): Uri? = null
    override fun delete(uri: Uri, selection: String?, selectionArgs: Array<out String>?): Int = 0
    override fun update(uri: Uri, values: ContentValues?, selection: String?, selectionArgs: Array<out String>?): Int = 0
}
