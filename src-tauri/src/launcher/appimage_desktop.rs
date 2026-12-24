#[cfg(target_os = "linux")]
pub fn integrate() {
    use std::path::Path;

    let Some(appimage) = std::env::var_os("APPIMAGE") else { return };
    let appimage = Path::new(&appimage);
    if !appimage.is_file() {
        return;
    }
    let Some(data) = dirs::data_dir() else { return };
    let apps = data.join("applications");
    let icons = data.join("icons").join("hicolor").join("128x128").join("apps");
    let desktop = apps.join("bm-launcher.desktop");
    let icon = icons.join("bm-launcher.png");

    let quoted: String = appimage
        .to_string_lossy()
        .chars()
        .flat_map(|c| match c {
            '"' | '`' | '$' | '\\' => vec!['\\', c],
            _ => vec![c],
        })
        .collect();
    let entry = format!(
        "[Desktop Entry]\n\
         Type=Application\n\
         Name=BM Launcher\n\
         Comment=Minecraft launcher with mods and modpacks\n\
         Exec=\"{quoted}\"\n\
         Icon={}\n\
         Terminal=false\n\
         Categories=Game;\n\
         StartupWMClass=BMLauncher\n\
         MimeType=x-scheme-handler/bmlauncher;\n\
         X-AppImage-Path={}\n",
        icon.display(),
        appimage.display()
    );
    if std::fs::read_to_string(&desktop).ok().as_deref() == Some(entry.as_str()) {
        return;
    }
    let result = (|| -> std::io::Result<()> {
        std::fs::create_dir_all(&icons)?;
        std::fs::write(&icon, include_bytes!("../../icons/128x128.png"))?;
        std::fs::create_dir_all(&apps)?;
        std::fs::write(&desktop, &entry)?;
        Ok(())
    })();
    match result {
        Ok(()) => crate::launcher::launcher_log::append_line(&format!("AppImage: ярлык в меню приложений → {}", appimage.display())),
        Err(e) => crate::launcher::launcher_log::append_line(&format!("AppImage: не смог положить ярлык в меню — {e}")),
    }
}

#[cfg(not(target_os = "linux"))]
pub fn integrate() {}
