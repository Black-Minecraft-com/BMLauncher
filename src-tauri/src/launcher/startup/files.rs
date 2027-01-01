use super::{Options, DISCORD, LOGIN};
use std::path::Path;
#[cfg(any(target_os = "linux", target_os = "macos"))]
use std::path::PathBuf;

#[cfg(target_os = "macos")]
fn location() -> Result<PathBuf, String> {
    dirs::home_dir()
        .map(|home| home.join("Library/LaunchAgents/wtf.bm.launcher.plist"))
        .ok_or_else(|| "HOME".to_owned())
}

#[cfg(target_os = "linux")]
fn location() -> Result<PathBuf, String> {
    dirs::config_dir()
        .map(|config| config.join("autostart/bm-launcher.desktop"))
        .ok_or_else(|| "XDG_CONFIG_HOME".to_owned())
}

#[cfg(any(target_os = "linux", test))]
fn desktop(exe: &str, discord: bool) -> String {
    let mut quoted = String::new();
    for ch in exe.chars() {
        match ch {
            '\\' => quoted.push_str(r"\\\\"),
            '"' | '`' | '$' => {
                quoted.push_str(r"\\");
                quoted.push(ch);
            }
            '%' => quoted.push_str("%%"),
            _ => quoted.push(ch),
        }
    }
    let extra = if discord {
        format!(" {DISCORD}")
    } else {
        String::new()
    };
    format!("[Desktop Entry]\nType=Application\nName=BM Launcher\nExec=\"{quoted}\" {LOGIN}{extra}\nTerminal=false\n")
}

#[cfg(any(target_os = "macos", test))]
fn agent(exe: &str, discord: bool) -> String {
    let path = exe
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    let extra = if discord {
        format!("<string>{DISCORD}</string>")
    } else {
        String::new()
    };
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>Label</key><string>wtf.bm.launcher</string>
    <key>ProgramArguments</key>
    <array><string>{path}</string><string>{LOGIN}</string>{extra}</array>
    <key>RunAtLoad</key><true/>
    <key>LimitLoadToSessionType</key><string>Aqua</string>
</dict>
</plist>
"#
    )
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn entry(discord: bool) -> Result<String, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    #[cfg(target_os = "linux")]
    let exe = std::env::var_os("APPIMAGE")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute() && p.is_file())
        .unwrap_or(exe);
    let path = exe
        .to_str()
        .filter(|v| !v.chars().any(char::is_control))
        .ok_or_else(|| exe.display().to_string())?;
    #[cfg(target_os = "linux")]
    return Ok(desktop(path, discord));
    #[cfg(target_os = "macos")]
    Ok(agent(path, discord))
}

fn read(file: &Path, plain: &str, with_discord: &str) -> Result<Options, String> {
    let contents = match std::fs::read_to_string(file) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(e.to_string()),
    };
    let discord = contents == with_discord;
    Ok(Options {
        enabled: discord || contents == plain,
        discord,
    })
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
pub fn options() -> Result<Options, String> {
    read(&location()?, &entry(false)?, &entry(true)?)
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
pub fn set(enabled: bool, discord: bool) -> Result<(), String> {
    let file = location()?;
    if enabled {
        let data = entry(discord)?;
        let dir = file.parent().ok_or_else(|| file.display().to_string())?;
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        crate::launcher::cosmetics::write_atomic(&file, data.as_bytes())?;
    } else if options()?.enabled {
        std::fs::remove_file(file).map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn linux_escapes_paths_and_percent_codes() {
        let text = desktop(r#"/home/Иван/BM 100% $"x".AppImage"#, true);
        assert!(text.contains(
            r#"Exec="/home/Иван/BM 100%% \\$\\"x\\".AppImage" --login-tray --login-discord"#
        ));
        assert!(!desktop("/opt/BM Launcher", false).contains(DISCORD));
    }

    #[test]
    fn mac_keeps_arguments_separate_and_escapes_xml() {
        let text = agent("/Applications/A & B.app/Contents/MacOS/BM Launcher", true);
        assert!(text.contains("A &amp; B.app"));
        assert!(text.contains("<string>--login-tray</string><string>--login-discord</string>"));
        assert!(!agent("/Applications/BM Launcher", false).contains(DISCORD));
    }

    #[test]
    fn recognizes_only_this_installation() {
        let file = std::env::temp_dir().join(format!("bm-login-{}", rand::random::<u64>()));
        for render in [desktop, agent] {
            let plain = render("/opt/BM", false);
            let discord = render("/opt/BM", true);
            let state = || read(&file, &plain, &discord).unwrap();
            assert!(!state().enabled);
            std::fs::write(&file, &plain).unwrap();
            assert!(state().enabled && !state().discord);
            std::fs::write(&file, &discord).unwrap();
            assert!(state().enabled && state().discord);
            std::fs::write(&file, render("/old/BM", true)).unwrap();
            assert!(!state().enabled);
            std::fs::remove_file(&file).unwrap();
        }
    }
}
