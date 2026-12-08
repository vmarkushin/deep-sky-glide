use crate::{Player, settings::Settings};
use std::{
    ffi::{CStr, c_char, c_void},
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
extern "C" fn roman_edit_settings() -> bool {
    ffi(false, || {
        Settings::edit()?;
        Ok(true)
    })
}

#[unsafe(no_mangle)]
extern "C" fn roman_interval() -> f64 {
    ffi(1.0 / 60.0, || {
        Ok(1.0 / f64::from(Settings::load()?.frames_per_second))
    })
}
