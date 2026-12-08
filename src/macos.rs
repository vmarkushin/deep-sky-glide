use crate::{
    Player,
    download::{self, Download, Progress},
    settings::Settings,
};
use serde_json::{Value, json};
use std::{
    ffi::{CStr, CString, c_char, c_void},
    panic::{AssertUnwindSafe, catch_unwind},
    path::Path,
    ptr::{self, NonNull},
};

fn ffi<T: Copy>(fallback: T, operation: impl FnOnce() -> anyhow::Result<T>) -> T {
    match catch_unwind(AssertUnwindSafe(operation)) {
        Ok(Ok(value)) => value,
        Ok(Err(error)) => {
            eprintln!("Deep Sky Glide: {error:#}");
            fallback
        }
        Err(_) => {
            eprintln!("Deep Sky Glide: renderer stopped after an internal error");
            fallback
        }
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn roman_create(
    view: *mut c_void,
    assets: *const c_char,
    width: u32,
    height: u32,
    points_w: f64,
    points_h: f64,
) -> *mut Player {
    ffi(ptr::null_mut(), || {
        let view = NonNull::new(view).ok_or_else(|| anyhow::anyhow!("Missing AppKit view"))?;
        anyhow::ensure!(!assets.is_null(), "Missing photo directory");
        // AppKit passes a borrowed, null-terminated path for the length of this call.
        let assets = unsafe { CStr::from_ptr(assets) }.to_str()?;
        let player = unsafe {
            Player::appkit(
                view,
                [width, height],
                [points_w, points_h],
                Path::new(assets),
                Settings::load()?,
            )
        }?;
        Ok(Box::into_raw(Box::new(player)))
    })
}

#[unsafe(no_mangle)]
unsafe extern "C" fn roman_frame(
    player: *mut Player,
    width: u32,
    height: u32,
    points_w: f64,
    points_h: f64,
) -> bool {
    ffi(false, || {
        let Some(player) = (unsafe { player.as_mut() }) else {
            return Ok(false);
        };
        player.resize([width, height], [points_w, points_h]);
        player.frame()?;
        Ok(true)
    })
}

#[unsafe(no_mangle)]
unsafe extern "C" fn roman_next(player: *mut Player) {
    ffi((), || {
        if let Some(player) = unsafe { player.as_mut() } {
            player.next_photo();
        }
        Ok(())
    });
}

#[unsafe(no_mangle)]
unsafe extern "C" fn roman_drop(player: *mut Player) {
    if !player.is_null() {
        // The native view owns exactly one handle and clears it immediately after this call.
        drop(unsafe { Box::from_raw(player) });
    }
}

#[unsafe(no_mangle)]
extern "C" fn roman_read_settings(defaults: bool) -> *mut c_char {
    settings_reply(|| {
        let settings = if defaults {
            Settings::default()
        } else {
            Settings::load()?
        };
        Ok(serde_json::to_value(settings)?)
    })
}

#[unsafe(no_mangle)]
unsafe extern "C" fn roman_save_settings(
    data: *const c_char,
    assets: *const c_char,
) -> *mut c_char {
    settings_reply(|| {
        anyhow::ensure!(
            !data.is_null() && !assets.is_null(),
            "Missing settings or photo directory"
        );
        // AppKit keeps both null-terminated strings valid for this call.
        let data = unsafe { CStr::from_ptr(data) };
        let assets = unsafe { CStr::from_ptr(assets) }.to_str()?;
        let settings: Settings = serde_json::from_slice(data.to_bytes())?;
        settings.save(Path::new(assets))?;
        Ok(Value::Null)
    })
}

fn settings_reply(operation: impl FnOnce() -> anyhow::Result<Value>) -> *mut c_char {
    ffi(ptr::null_mut(), || {
        let result = match operation() {
            Ok(value) => json!({ "value": value }),
            Err(error) => json!({ "error": format!("{error:#}") }),
        };
        Ok(CString::new(serde_json::to_vec(&result)?)?.into_raw())
    })
}

#[unsafe(no_mangle)]
extern "C" fn roman_download_catalog() -> *mut c_char {
    settings_reply(|| {
        Ok(json!(
            download::catalog()?
                .into_iter()
                .map(|photo| {
                    let size = download::download_size(photo.bytes);
                    json!({ "photo": photo, "size": size })
                })
                .collect::<Vec<_>>()
        ))
    })
}

#[unsafe(no_mangle)]
unsafe extern "C" fn roman_start_download(
    folder: *const c_char,
    quality: u8,
    selected: *const c_char,
    handle: &mut *mut Download,
) -> *mut c_char {
    settings_reply(|| {
        let folder = if folder.is_null() {
            None
        } else {
            // AppKit keeps the null-terminated path valid for this call.
            Some(unsafe { CStr::from_ptr(folder) }.to_str()?.into())
        };
        anyhow::ensure!(!selected.is_null(), "Choose at least one NASA photo.");
        let selected = unsafe { CStr::from_ptr(selected) };
        let photos: Vec<String> = serde_json::from_slice(selected.to_bytes())?;
        *handle = Box::into_raw(Box::new(Download::start(folder, quality, &photos)?));
        Ok(Value::Null)
    })
}

#[unsafe(no_mangle)]
extern "C" fn roman_poll_download(download: &mut Download) -> *mut c_char {
    settings_reply(|| {
        Ok(match download.poll()? {
            Progress::Running(message) => json!({ "message": message }),
            Progress::Ready(folder) => json!({ "folder": folder }),
            Progress::Stopped => Value::Null,
        })
    })
}

#[unsafe(no_mangle)]
extern "C" fn roman_stop_download(download: &mut Download) {
    download.stop();
}

#[unsafe(no_mangle)]
unsafe extern "C" fn roman_drop_download(download: *mut Download) {
    if !download.is_null() {
        drop(unsafe { Box::from_raw(download) });
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn roman_free_settings(reply: *mut c_char) {
    if !reply.is_null() {
        // Only strings returned by settings_reply are passed back here.
        drop(unsafe { CString::from_raw(reply) });
    }
}

#[unsafe(no_mangle)]
extern "C" fn roman_interval() -> f64 {
    ffi(1.0 / 60.0, || {
        Ok(1.0 / f64::from(Settings::load()?.frames_per_second))
    })
}
