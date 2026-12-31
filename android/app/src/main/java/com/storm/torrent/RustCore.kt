package com.storm.torrent

object RustCore {
    init {
        System.loadLibrary("storm_torrent_core")
    }

    external fun startServer(dataDir: String, privateDir: String, osLang: String): String
    external fun updateStoragePaths(dataDir: String, privateDir: String, osLang: String): Boolean
    external fun stopServer()
    external fun addExternalUri(uri: String): Boolean
    external fun getDownloadDir(): String
}
