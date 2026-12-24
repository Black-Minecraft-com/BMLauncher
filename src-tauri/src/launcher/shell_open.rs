use std::path::Path;
use std::process::Command;

pub fn reveal_path(path: &Path) -> Result<(), String> {
    if !path.exists() {
        std::fs::create_dir_all(path).map_err(|e| e.to_string())?;
    }
    #[cfg(target_os = "windows")]
    {
        Command::new("explorer")
            .arg(path)
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    #[cfg(target_os = "macos")]
    {
        Command::new("open")
            .arg(path)
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        Command::new("xdg-open")
            .arg(path)
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

pub fn open_url(url: &str) -> Result<(), String> {
    let url = url.trim();
    let ok = (url.starts_with("https://") || url.starts_with("http://"))
        && url.len() < 2048
        && !url.chars().any(|c| c.is_control() || c == '"' || c == ' ');
    if !ok {
        return Err("Эту ссылку открыть нельзя".into());
    }
    #[cfg(target_os = "windows")]
    {
        Command::new("rundll32")
            .args(["url.dll,FileProtocolHandler", url])
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    #[cfg(target_os = "macos")]
    {
        Command::new("open").arg(url).spawn().map_err(|e| e.to_string())?;
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        Command::new("xdg-open").arg(url).spawn().map_err(|e| e.to_string())?;
    }
    Ok(())
}

const VIEWABLE: &[&str] = &[
    "txt", "log", "json", "json5", "toml", "cfg", "conf", "ini", "properties", "yml", "yaml", "md", "snbt", "png", "jpg",
    "jpeg", "gif", "webp", "bmp",
];

pub fn open_or_select(path: &Path) -> Result<(), String> {
    let viewable = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| VIEWABLE.contains(&e.to_ascii_lowercase().as_str()))
        .unwrap_or(false);
    if path.is_file() && viewable {
        #[cfg(target_os = "windows")]
        {
            Command::new("explorer").arg(path).spawn().map_err(|e| e.to_string())?;
        }
        #[cfg(target_os = "macos")]
        {
            Command::new("open").arg(path).spawn().map_err(|e| e.to_string())?;
        }
        #[cfg(all(unix, not(target_os = "macos")))]
        {
            Command::new("xdg-open").arg(path).spawn().map_err(|e| e.to_string())?;
        }
        return Ok(());
    }
    #[cfg(target_os = "windows")]
    {
        let mut arg = std::ffi::OsString::from("/select,");
        arg.push(path.as_os_str());
        Command::new("explorer").arg(arg).spawn().map_err(|e| e.to_string())?;
        Ok(())
    }
    #[cfg(not(target_os = "windows"))]
    {
        reveal_path(path.parent().unwrap_or(path))
    }
}

pub fn reveal_file(path: &Path) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        Command::new("explorer")
            .raw_arg(format!("/select,\"{}\"", path.display()))
            .spawn()
            .map_err(|e| e.to_string())?;
        Ok(())
    }
    #[cfg(target_os = "macos")]
    {
        Command::new("open")
            .arg("-R")
            .arg(path)
            .spawn()
            .map_err(|e| e.to_string())?;
        Ok(())
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        reveal_path(path.parent().unwrap_or(path))
    }
}
