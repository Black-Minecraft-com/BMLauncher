use std::path::{Path, PathBuf};

use serde::Serialize;

pub struct Known {
    pub id: &'static str,
    pub name: &'static str,
    files: &'static [&'static str],
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Editor {
    pub id: String,
    pub name: String,
    pub path: PathBuf,
}

const fn known(id: &'static str, name: &'static str, files: &'static [&'static str]) -> Known {
    Known { id, name, files }
}

#[cfg(windows)]
pub const KNOWN: &[Known] = &[
    known("notepadpp", "Notepad++", &["Notepad++/notepad++.exe", "scoop/apps/notepadplusplus/current/notepad++.exe"]),
    known("vscode", "VS Code", &["Microsoft VS Code/Code.exe", "scoop/apps/vscode/current/Code.exe"]),
    known("vscodium", "VSCodium", &["VSCodium/VSCodium.exe", "scoop/apps/vscodium/current/VSCodium.exe"]),
    known("sublime", "Sublime Text", &["Sublime Text/sublime_text.exe", "Sublime Text 3/sublime_text.exe", "scoop/apps/sublime-text/current/sublime_text.exe"]),
    known("cursor", "Cursor", &["cursor/Cursor.exe"]),
    known("zed", "Zed", &["Zed/Zed.exe"]),
    known("notepad3", "Notepad3", &["Notepad3/Notepad3.exe"]),
    known("geany", "Geany", &["Geany/bin/geany.exe"]),
];

#[cfg(target_os = "macos")]
pub const KNOWN: &[Known] = &[
    known("vscode", "VS Code", &["Visual Studio Code.app"]),
    known("vscodium", "VSCodium", &["VSCodium.app"]),
    known("sublime", "Sublime Text", &["Sublime Text.app"]),
    known("cursor", "Cursor", &["Cursor.app"]),
    known("zed", "Zed", &["Zed.app"]),
    known("coteditor", "CotEditor", &["CotEditor.app"]),
    known("bbedit", "BBEdit", &["BBEdit.app"]),
    known("textmate", "TextMate", &["TextMate.app"]),
];

#[cfg(all(unix, not(target_os = "macos")))]
pub const KNOWN: &[Known] = &[
    known("vscode", "VS Code", &["code", "com.visualstudio.code"]),
    known("vscodium", "VSCodium", &["codium", "vscodium", "com.vscodium.codium"]),
    known("sublime", "Sublime Text", &["subl", "sublime_text", "com.sublimetext.three"]),
    known("cursor", "Cursor", &["cursor"]),
    known("zed", "Zed", &["zed", "zeditor", "dev.zed.Zed"]),
    known("kate", "Kate", &["kate", "org.kde.kate"]),
    known("kwrite", "KWrite", &["kwrite", "org.kde.kwrite"]),
    known("gnome", "GNOME Text Editor", &["gnome-text-editor", "org.gnome.TextEditor"]),
    known("gedit", "gedit", &["gedit", "org.gnome.gedit"]),
    known("xed", "Xed", &["xed"]),
    known("mousepad", "Mousepad", &["mousepad", "org.xfce.mousepad"]),
    known("geany", "Geany", &["geany", "org.geany.Geany"]),
    known("notepadqq", "Notepadqq", &["notepadqq", "com.notepadqq.Notepadqq"]),
];

pub fn by_id(id: &str) -> Option<&'static Known> {
    KNOWN.iter().find(|k| k.id == id)
}

impl Known {
    pub fn locate(&self) -> Option<Editor> {
        self.locate_in(&roots()).or_else(|| self.registered())
    }

    fn locate_in(&self, roots: &[PathBuf]) -> Option<Editor> {
        self.files
            .iter()
            .flat_map(|file| roots.iter().map(move |root| root.join(file)))
            .find(|path| is_program(path))
            .map(|path| self.at(path))
    }

    fn at(&self, path: PathBuf) -> Editor {
        Editor { id: self.id.into(), name: self.name.into(), path }
    }

    #[cfg(windows)]
    fn registered(&self) -> Option<Editor> {
        let exe = Path::new(self.files.first()?).file_name()?.to_str()?;
        registry::program(exe).filter(|path| is_program(path)).map(|path| self.at(path))
    }

    #[cfg(not(windows))]
    fn registered(&self) -> Option<Editor> {
        None
    }
}

pub fn installed() -> Vec<Editor> {
    KNOWN.iter().filter_map(Known::locate).collect()
}

#[cfg(windows)]
fn roots() -> Vec<PathBuf> {
    let env = |name: &str| std::env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from);
    let mut out: Vec<PathBuf> = ["ProgramW6432", "ProgramFiles", "ProgramFiles(x86)"].into_iter().filter_map(env).collect();
    if let Some(local) = env("LOCALAPPDATA") {
        out.push(local.join("Programs"));
    }
    out.extend(dirs::home_dir());
    out
}

#[cfg(target_os = "macos")]
fn roots() -> Vec<PathBuf> {
    let mut out = vec![PathBuf::from("/Applications")];
    out.extend(dirs::home_dir().map(|home| home.join("Applications")));
    out
}

#[cfg(all(unix, not(target_os = "macos")))]
fn roots() -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = std::env::var_os("PATH")
        .map(|path| std::env::split_paths(&path).filter(|dir| dir.is_absolute()).collect())
        .unwrap_or_default();
    out.extend(["/usr/local/bin", "/usr/bin", "/snap/bin", "/var/lib/flatpak/exports/bin"].map(PathBuf::from));
    if let Some(home) = dirs::home_dir() {
        out.push(home.join(".local/bin"));
        out.push(home.join(".local/share/flatpak/exports/bin"));
    }
    out
}

#[cfg(windows)]
pub fn is_program(path: &Path) -> bool {
    path.is_absolute() && path.is_file() && path.extension().is_some_and(|e| e.eq_ignore_ascii_case("exe"))
}

#[cfg(unix)]
pub fn is_program(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    if !path.is_absolute() {
        return false;
    }
    if is_bundle(path) {
        return true;
    }
    path.metadata().is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
}

#[cfg(unix)]
pub fn is_bundle(path: &Path) -> bool {
    cfg!(target_os = "macos") && path.is_dir() && path.extension().is_some_and(|e| e.eq_ignore_ascii_case("app"))
}

#[cfg(windows)]
mod registry {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use std::path::PathBuf;

    use windows_sys::Win32::Foundation::ERROR_SUCCESS;
    use windows_sys::Win32::System::Registry::{RegGetValueW, HKEY, HKEY_CLASSES_ROOT, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ};

    pub fn program(exe: &str) -> Option<PathBuf> {
        let app = format!("Software\\Microsoft\\Windows\\CurrentVersion\\App Paths\\{exe}");
        let command = format!("Applications\\{exe}\\shell\\open\\command");
        let places = [(HKEY_CURRENT_USER, &app), (HKEY_LOCAL_MACHINE, &app), (HKEY_CLASSES_ROOT, &command)];
        let found = places.into_iter().find_map(|(root, key)| default_value(root, key).and_then(|text| program_of(&text)));
        found
    }

    pub fn program_of(command: &str) -> Option<PathBuf> {
        let text = command.trim();
        let path = match text.strip_prefix('"') {
            Some(rest) => rest.split('"').next()?,
            None => &text[..text.to_ascii_lowercase().find(".exe")? + 4],
        };
        (!path.is_empty()).then(|| PathBuf::from(path))
    }

    fn default_value(root: HKEY, key: &str) -> Option<String> {
        let key: Vec<u16> = OsStr::new(key).encode_wide().chain(std::iter::once(0)).collect();
        let mut buf = vec![0u16; 2048];
        let mut size = (buf.len() * 2) as u32;
        let rc = unsafe {
            RegGetValueW(root, key.as_ptr(), std::ptr::null(), RRF_RT_REG_SZ, std::ptr::null_mut(), buf.as_mut_ptr().cast(), &mut size)
        };
        if rc != ERROR_SUCCESS {
            return None;
        }
        let len = (size as usize / 2).min(buf.len());
        Some(String::from_utf16_lossy(&buf[..len]).trim_end_matches('\0').to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn install(root: &Path, file: &str) -> PathBuf {
        let path = root.join(file);
        if cfg!(target_os = "macos") {
            std::fs::create_dir_all(&path).unwrap();
            return path;
        }
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, b"x").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        path
    }

    #[test]
    fn finds_an_editor_in_any_root() {
        let dir = super::super::tests::Scratch::new("find");
        let roots = [dir.path().join("a"), dir.path().join("b")];
        let vscode = by_id("vscode").unwrap();
        assert_eq!(vscode.locate_in(&roots), None);
        let path = install(&roots[1], vscode.files[0]);
        let found = vscode.locate_in(&roots).unwrap();
        assert_eq!((found.id.as_str(), found.name.as_str()), ("vscode", "VS Code"));
        assert_eq!(found.path, path);
        assert_eq!(by_id("sublime").unwrap().locate_in(&roots), None);
    }

    #[test]
    fn first_root_wins() {
        let dir = super::super::tests::Scratch::new("order");
        let roots = [dir.path().join("a"), dir.path().join("b")];
        let known = &KNOWN[0];
        install(&roots[1], known.files[0]);
        let first = install(&roots[0], known.files[0]);
        assert_eq!(known.locate_in(&roots).unwrap().path, first);
    }

    #[test]
    fn ids_are_unique() {
        let ids: std::collections::BTreeSet<_> = KNOWN.iter().map(|k| k.id).collect();
        assert_eq!(ids.len(), KNOWN.len());
        assert!(!ids.contains("system") && !ids.contains("custom"));
    }

    #[test]
    fn only_real_programs_count() {
        let dir = super::super::tests::Scratch::new("program");
        let text = dir.path().join("notes.txt");
        std::fs::write(&text, b"x").unwrap();
        assert!(!is_program(&text));
        assert!(!is_program(dir.path()));
        assert!(!is_program(&dir.path().join("gone.exe")));
        assert!(!is_program(Path::new("notepad.exe")));
    }

    #[cfg(windows)]
    #[test]
    fn scripts_are_not_programs() {
        let dir = super::super::tests::Scratch::new("script");
        for name in ["run.bat", "run.cmd"] {
            let path = dir.path().join(name);
            std::fs::write(&path, b"x").unwrap();
            assert!(!is_program(&path));
        }
    }

    #[cfg(windows)]
    #[test]
    fn registry_commands_give_the_program() {
        let path = PathBuf::from("D:\\My Apps\\Notepad++\\notepad++.exe");
        assert_eq!(registry::program_of("\"D:\\My Apps\\Notepad++\\notepad++.exe\" \"%1\""), Some(path.clone()));
        assert_eq!(registry::program_of("D:\\My Apps\\Notepad++\\notepad++.exe %1"), Some(path));
        assert_eq!(registry::program_of(""), None);
    }
}
