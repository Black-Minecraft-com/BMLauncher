#[tauri::command]
pub fn window_snap_layouts(window: tauri::WebviewWindow) {
    #[cfg(windows)]
    imp::open(&window);
    #[cfg(not(windows))]
    let _ = window;
}

#[cfg(windows)]
mod imp {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
        SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, VK_LWIN,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::GetForegroundWindow;

    const VK_Z: u16 = 0x5A;

    fn key(vk: u16, up: bool) -> INPUT {
        INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: vk,
                    wScan: 0,
                    dwFlags: if up { KEYEVENTF_KEYUP } else { 0 },
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        }
    }

    pub fn open(window: &tauri::WebviewWindow) {
        let Ok(hwnd) = window.hwnd() else { return };
        if unsafe { GetForegroundWindow() } != hwnd.0 as _ {
            return;
        }
        let keys = [key(VK_LWIN, false), key(VK_Z, false), key(VK_Z, true), key(VK_LWIN, true)];
        unsafe {
            SendInput(keys.len() as u32, keys.as_ptr(), std::mem::size_of::<INPUT>() as i32);
        }
    }
}
