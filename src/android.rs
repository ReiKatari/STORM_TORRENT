use std::path::PathBuf;
use std::sync::{Arc, Mutex, OnceLock};

use jni::objects::{JClass, JString};
use jni::sys::{jboolean, jstring, JNI_FALSE, JNI_TRUE};
use jni::JNIEnv;
use rand::Rng;

use crate::engine::TorrentEngine;
use crate::models::AddTorrentRequest;
use crate::storage;
use crate::web::{self, WebServerHandle};

struct AndroidRuntime {
    rt: tokio::runtime::Runtime,
    engine: Arc<TorrentEngine>,
    web: WebServerHandle,
    port: u16,
    token: String,
}

static ANDROID_RUNTIME: OnceLock<Mutex<Option<AndroidRuntime>>> = OnceLock::new();

fn runtime_slot() -> &'static Mutex<Option<AndroidRuntime>> {
    ANDROID_RUNTIME.get_or_init(|| Mutex::new(None))
}

fn jstring_to_rust(env: &mut JNIEnv<'_>, s: &JString<'_>) -> String {
    if s.is_null() {
        return String::new();
    }
    env.get_string(s)
        .map(|js| js.to_string_lossy().into_owned())
        .unwrap_or_default()
}

fn rust_to_jstring(env: &mut JNIEnv<'_>, s: &str) -> jstring {
    match env.new_string(s) {
        Ok(js) => js.into_raw(),
        Err(_) => std::ptr::null_mut(),
    }
}

#[no_mangle]
pub extern "system" fn Java_com_storm_torrent_RustCore_startServer<'local>(
    mut env: JNIEnv<'local>,
    _cls: JClass<'local>,
    data_dir: JString<'local>,
    private_dir: JString<'local>,
    os_lang: JString<'local>,
) -> jstring {
    let data_dir_str = jstring_to_rust(&mut env, &data_dir);
    let private_dir_str = jstring_to_rust(&mut env, &private_dir);
    let os_lang_str = jstring_to_rust(&mut env, &os_lang);

    if data_dir_str.trim().is_empty() {
        return rust_to_jstring(&mut env, "");
    }
    let data_path = PathBuf::from(data_dir_str.trim());
    let private_path = if private_dir_str.trim().is_empty() {
        data_path.clone()
    } else {
        PathBuf::from(private_dir_str.trim())
    };
    storage::set_android_paths(data_path.clone(), private_path, os_lang_str);

    // Check existing runtime without holding Mutex across async startup
    {
        let slot = runtime_slot().lock().unwrap_or_else(|e| e.into_inner());
        if let Some(existing) = slot.as_ref() {
            let info = format!("{}:{}", existing.port, existing.token);
            return rust_to_jstring(&mut env, &info);
        }
    }

    let init_res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| -> Option<AndroidRuntime> {
        let rt = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(4)
            .enable_all()
            .build()
            .ok()?;

        let mut settings = storage::load_settings();
        let meta = storage::load_meta_store();

        // Enforce mobile low-RAM defaults
        if settings.write_cache_mib == 0 || settings.write_cache_mib > 16 {
            settings.write_cache_mib = 16;
        }
        if settings.max_peers_per_torrent == 0 || settings.max_peers_per_torrent > 64 {
            settings.max_peers_per_torrent = 64;
        }
        if settings.encryption_mode.trim().is_empty() {
            settings.encryption_mode = "prefer".to_string();
        }
        if settings.download_dir.trim().is_empty() {
            settings.download_dir = data_path.join("Downloads").to_string_lossy().to_string();
        }
        let _ = std::fs::create_dir_all(&settings.download_dir);

        let engine = rt.block_on(TorrentEngine::new(settings, meta)).ok()?;

        let mut raw_tok = [0u8; 32];
        rand::rng().fill(&mut raw_tok);
        let token: String = raw_tok.iter().map(|b| format!("{b:02x}")).collect();

        let (port, web) = rt
            .block_on(web::start_embedded_android_server(
                Arc::clone(&engine),
                token.clone(),
            ))
            .ok()?;

        Some(AndroidRuntime {
            rt,
            engine,
            web,
            port,
            token,
        })
    }));

    let Ok(Some(new_rt)) = init_res else {
        return rust_to_jstring(&mut env, "");
    };

    let mut slot = runtime_slot().lock().unwrap_or_else(|e| e.into_inner());
    if let Some(existing) = slot.as_ref() {
        new_rt.web.shutdown();
        let info = format!("{}:{}", existing.port, existing.token);
        return rust_to_jstring(&mut env, &info);
    }
    let result = format!("{}:{}", new_rt.port, new_rt.token);
    *slot = Some(new_rt);
    rust_to_jstring(&mut env, &result)
}

#[no_mangle]
pub extern "system" fn Java_com_storm_torrent_RustCore_updateStoragePaths<'local>(
    mut env: JNIEnv<'local>,
    _cls: JClass<'local>,
    data_dir: JString<'local>,
    private_dir: JString<'local>,
    os_lang: JString<'local>,
) -> jboolean {
    let data_dir_str = jstring_to_rust(&mut env, &data_dir);
    let private_dir_str = jstring_to_rust(&mut env, &private_dir);
    let os_lang_str = jstring_to_rust(&mut env, &os_lang);

    if data_dir_str.trim().is_empty() {
        return JNI_FALSE;
    }
    let data_path = PathBuf::from(data_dir_str.trim());
    let private_path = if private_dir_str.trim().is_empty() {
        data_path.clone()
    } else {
        PathBuf::from(private_dir_str.trim())
    };
    storage::set_android_paths(data_path.clone(), private_path.clone(), os_lang_str);

    let engine_opt = {
        let slot = runtime_slot().lock().unwrap_or_else(|e| e.into_inner());
        slot.as_ref().map(|rt| Arc::clone(&rt.engine))
    };

    let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let new_dl = data_path.join("Downloads");
        let _ = std::fs::create_dir_all(&new_dl);
        if let Some(engine) = engine_opt {
            let mut settings = engine
                .settings
                .read()
                .unwrap_or_else(|e| e.into_inner())
                .clone();
            let cur_dir = settings.download_dir.trim().to_string();
            let private_prefix = private_path.to_string_lossy().to_string();
            let should_promote = cur_dir.is_empty()
                || cur_dir.contains("storm_torrent_fallback")
                || (!private_prefix.is_empty() && cur_dir.starts_with(&private_prefix));
            if should_promote {
                settings.download_dir = new_dl.to_string_lossy().to_string();
                let _ = engine.update_settings(settings);
            }
        }
        true
    }));

    if matches!(res, Ok(true)) {
        JNI_TRUE
    } else {
        JNI_FALSE
    }
}

#[no_mangle]
pub extern "system" fn Java_com_storm_torrent_RustCore_stopServer(
    _env: JNIEnv<'_>,
    _cls: JClass<'_>,
) {
    let taken = {
        let mut slot = runtime_slot().lock().unwrap_or_else(|e| e.into_inner());
        slot.take()
    };
    if let Some(runtime) = taken {
        let AndroidRuntime { rt, engine, web, .. } = runtime;
        web.shutdown();
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            engine.graceful_shutdown();
        }));
        drop(engine);
        rt.shutdown_timeout(std::time::Duration::from_secs(3));
    }
}

#[no_mangle]
pub extern "system" fn Java_com_storm_torrent_RustCore_addExternalUri<'local>(
    mut env: JNIEnv<'local>,
    _cls: JClass<'local>,
    uri: JString<'local>,
) -> jboolean {
    let raw = jstring_to_rust(&mut env, &uri);
    let trimmed = raw.trim().to_string();
    if trimmed.is_empty() {
        return JNI_FALSE;
    }

    let (rt_handle, engine) = {
        let slot = runtime_slot().lock().unwrap_or_else(|e| e.into_inner());
        let Some(runtime) = slot.as_ref() else {
            return JNI_FALSE;
        };
        (runtime.rt.handle().clone(), Arc::clone(&runtime.engine))
    };

    let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let lower = trimmed.to_ascii_lowercase();
        if lower.starts_with("magnet:")
            || lower.starts_with("http://")
            || lower.starts_with("https://")
        {
            rt_handle
                .block_on(engine.add_torrent_url(&trimmed, AddTorrentRequest::default()))
                .is_ok()
        } else if let Ok(bytes) = std::fs::read(&trimmed) {
            rt_handle
                .block_on(engine.add_torrent_bytes(bytes, AddTorrentRequest::default()))
                .is_ok()
        } else {
            false
        }
    }));

    if matches!(res, Ok(true)) {
        JNI_TRUE
    } else {
        JNI_FALSE
    }
}

#[no_mangle]
pub extern "system" fn Java_com_storm_torrent_RustCore_getDownloadDir<'local>(
    mut env: JNIEnv<'local>,
    _cls: JClass<'local>,
) -> jstring {
    let dir = {
        let slot = runtime_slot().lock().unwrap_or_else(|e| e.into_inner());
        if let Some(runtime) = slot.as_ref() {
            runtime
                .engine
                .settings
                .read()
                .unwrap_or_else(|e| e.into_inner())
                .download_dir
                .clone()
        } else {
            storage::default_download_dir().to_string_lossy().to_string()
        }
    };
    rust_to_jstring(&mut env, &dir)
}
