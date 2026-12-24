use std::ffi::c_void;
use std::sync::mpsc;
use std::time::Duration;

use objc2::rc::autoreleasepool;
use objc2::{msg_send, sel, MainThreadMarker};
use objc2_app_kit::{NSApplication, NSApplicationActivationOptions, NSRunningApplication, NSWorkspace};
use objc2_core_foundation::{CFDictionary, CFNumber, CFNumberType, CFString};
use objc2_core_graphics::{
    kCGNullWindowID, kCGWindowLayer, kCGWindowOwnerPID, CGWindowListCopyWindowInfo, CGWindowListOption,
};
use tauri::AppHandle;

pub type Handle = ();

pub fn refusal() -> Option<&'static str> {
    None
}

fn number(info: &CFDictionary, key: &CFString) -> Option<i64> {
    let mut out = 0i64;
    unsafe {
        let raw = info.value((key as *const CFString).cast::<c_void>()).cast::<CFNumber>();
        let read = raw.as_ref()?.value(CFNumberType::SInt64Type, (&mut out as *mut i64).cast::<c_void>());
        read.then_some(out)
    }
}

pub fn game_window(pid: u32) -> Option<()> {
    let options = CGWindowListOption::OptionOnScreenOnly | CGWindowListOption::ExcludeDesktopElements;
    let windows = CGWindowListCopyWindowInfo(options, kCGNullWindowID)?;
    (0..windows.count()).find_map(|i| unsafe {
        let info = windows.value_at_index(i).cast::<CFDictionary>().as_ref()?;
        let ours = number(info, kCGWindowOwnerPID)? == i64::from(pid) && number(info, kCGWindowLayer)? == 0;
        ours.then_some(())
    })
}

pub fn foreground_pid() -> u32 {
    autoreleasepool(|_| {
        NSWorkspace::sharedWorkspace()
            .frontmostApplication()
            .and_then(|front| u32::try_from(front.processIdentifier()).ok())
            .unwrap_or(0)
    })
}

pub fn allow(_pid: u32) {}

fn activate(pid: u32) -> bool {
    let Some(mtm) = MainThreadMarker::new() else {
        return false;
    };
    let Some(game) = i32::try_from(pid).ok().and_then(NSRunningApplication::runningApplicationWithProcessIdentifier) else {
        return false;
    };
    let all = NSApplicationActivationOptions::ActivateAllWindows;
    let ours = NSApplication::sharedApplication(mtm);
    let polite: bool = unsafe { msg_send![&*ours, respondsToSelector: sel!(yieldActivationToApplication:)] };
    if polite && ours.isActive() {
        ours.yieldActivationToApplication(&game);
        return game.activateFromApplication_options(&NSRunningApplication::currentApplication(), all);
    }
    #[allow(deprecated)]
    let over = NSApplicationActivationOptions::ActivateIgnoringOtherApps;
    game.activateWithOptions(all | over)
}

pub fn raise(app: &AppHandle, pid: u32, _window: ()) -> bool {
    let (tell, hear) = mpsc::channel();
    let asked = app.run_on_main_thread(move || {
        let _ = tell.send(activate(pid));
    });
    asked.is_ok() && hear.recv_timeout(Duration::from_secs(5)).unwrap_or(false)
}
