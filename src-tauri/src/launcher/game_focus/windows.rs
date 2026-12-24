use tauri::AppHandle;
use windows_sys::core::BOOL;
use windows_sys::Win32::Foundation::{HWND, LPARAM};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    AllowSetForegroundWindow, BringWindowToTop, EnumWindows, GetForegroundWindow, GetWindow,
    GetWindowTextLengthW, GetWindowThreadProcessId, IsIconic, IsWindowVisible, SetForegroundWindow,
    ShowWindow, GW_OWNER, SW_RESTORE,
};

struct Search {
    pid: u32,
    found: HWND,
}

unsafe extern "system" fn visit(hwnd: HWND, data: LPARAM) -> BOOL {
    let search = unsafe { &mut *(data as *mut Search) };
    let mut owner_pid = 0u32;
    unsafe { GetWindowThreadProcessId(hwnd, &mut owner_pid) };
    if owner_pid != search.pid {
        return 1;
    }
    let real = unsafe { IsWindowVisible(hwnd) } != 0
        && unsafe { GetWindow(hwnd, GW_OWNER) }.is_null()
        && unsafe { GetWindowTextLengthW(hwnd) } > 0;
    if !real {
        return 1;
    }
    search.found = hwnd;
    0
}

pub type Handle = usize;

pub fn refusal() -> Option<&'static str> {
    None
}

pub fn game_window(pid: u32) -> Option<usize> {
    let mut search = Search { pid, found: std::ptr::null_mut() };
    unsafe { EnumWindows(Some(visit), &mut search as *mut Search as LPARAM) };
    (!search.found.is_null()).then_some(search.found as usize)
}

pub fn foreground_pid() -> u32 {
    let hwnd = unsafe { GetForegroundWindow() };
    if hwnd.is_null() {
        return 0;
    }
    let mut pid = 0u32;
    unsafe { GetWindowThreadProcessId(hwnd, &mut pid) };
    pid
}

pub fn allow(pid: u32) {
    unsafe { AllowSetForegroundWindow(pid) };
}

pub fn raise(_app: &AppHandle, _pid: u32, window: usize) -> bool {
    let hwnd = window as HWND;
    unsafe {
        if IsIconic(hwnd) != 0 {
            ShowWindow(hwnd, SW_RESTORE);
        }
        BringWindowToTop(hwnd);
        SetForegroundWindow(hwnd) != 0
    }
}
