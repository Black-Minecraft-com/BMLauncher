use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

const PORTABLE_MARKER: &str = "portable.txt";
const PORTABLE_OFF: &str = "off";
const PORTABLE_DATA_DIR: &str = "data";
const PORTABLE_NAMED_DIR: &str = "BM Launcher";
const SETTINGS_DIR: &str = "launcher";
const STANDARD_DIR_NAME: &str = "BMLauncher";
const LEGACY_DIR_NAME: &str = "blau-launcher";
const LEGACY_IDENTIFIER: &str = "com.blau.launcher";
const WEBVIEW_DIR: &str = "webview";
const WEBVIEW_PROFILE: &str = "EBWebView";
const DEFAULT_MINECRAFT_DIR: &str = "minecraft";

#[derive(Debug, Clone)]
pub struct DataLayout {
    portable: bool,
    root: PathBuf,
    portable_blocked: bool,
    fresh: bool,
}

static LAYOUT: OnceLock<DataLayout> = OnceLock::new();

impl DataLayout {
    pub fn current() -> &'static DataLayout {
        LAYOUT.get_or_init(Self::detect)
    }

    fn detect() -> Self {
        let mut layout = Self::detect_root();
        layout.fresh = !layout.root.join("launcher").exists();
        layout
    }

    #[cfg(debug_assertions)]
    fn newcomer() -> Option<Self> {
        let root = PathBuf::from(std::env::var_os("BM_NEWCOMER")?);
        std::fs::create_dir_all(&root).ok()?;
        Some(Self { portable: true, root, portable_blocked: false, fresh: false })
    }

    fn detect_root() -> Self {
        #[cfg(debug_assertions)]
        if let Some(layout) = Self::newcomer() {
            return layout;
        }
        let standard = dirs::config_dir().map(|b| adopt_legacy_dir(&b));
        let Some(exe_dir) = Self::exe_dir() else {
            return Self::standard(standard, false);
        };
        if !wants_portable(&exe_dir) {
            return Self::standard(standard, false);
        }
        let root = portable_dir(&exe_dir, crate::launcher::solo::is_solo());
        if std::fs::create_dir_all(&root).is_ok() && dir_is_writable(&root) {
            return Self { portable: true, root, portable_blocked: false, fresh: false };
        }
        Self::standard(standard, true)
    }

    fn standard(root: Option<PathBuf>, portable_blocked: bool) -> Self {
        Self {
            portable: false,
            root: root.unwrap_or_else(|| PathBuf::from(STANDARD_DIR_NAME)),
            portable_blocked,
            fresh: false,
        }
    }

    fn exe_dir() -> Option<PathBuf> {
        let exe = std::env::current_exe().ok()?;
        let exe = std::fs::canonicalize(&exe).unwrap_or(exe);
        exe.parent().map(|p| PathBuf::from(path_for_display(p)))
    }

    pub fn is_fresh_install(&self) -> bool {
        self.fresh
    }

    pub fn is_portable(&self) -> bool {
        self.portable
    }

    pub fn portable_blocked(&self) -> bool {
        self.portable_blocked
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn default_minecraft_root(&self) -> PathBuf {
        self.root.join(DEFAULT_MINECRAFT_DIR)
    }

    pub fn webview_data_dir(&self) -> PathBuf {
        let dir = self.root.join(WEBVIEW_DIR);
        if !self.portable {
            if let Some(old) = dirs::data_local_dir().map(|b| b.join(LEGACY_IDENTIFIER)) {
                adopt_old_webview(&old, &dir);
            }
        }
        dir
    }

    pub fn resolve_user_path(&self, raw: &str) -> PathBuf {
        let p = PathBuf::from(raw);
        if p.is_absolute() {
            self.remap_legacy(p)
        } else {
            self.relative_base().join(p)
        }
    }

    pub fn store_user_path(&self, path: &Path) -> String {
        if self.portable {
            if let Ok(rel) = path.strip_prefix(self.relative_base()) {
                if !rel.as_os_str().is_empty() {
                    return rel.to_string_lossy().into_owned();
                }
            }
        }
        path_for_display(path)
    }

    fn remap_legacy(&self, p: PathBuf) -> PathBuf {
        if self.portable || p.exists() {
            return p;
        }
        let Some(legacy) = dirs::config_dir().map(|b| b.join(LEGACY_DIR_NAME)) else {
            return p;
        };
        match p.strip_prefix(&legacy) {
            Ok(rest) => self.root.join(rest),
            Err(_) => p,
        }
    }

    fn relative_base(&self) -> &Path {
        if self.portable {
            self.root.parent().unwrap_or(&self.root)
        } else {
            &self.root
        }
    }
}

fn adopt_legacy_dir(base: &Path) -> PathBuf {
    let current = base.join(STANDARD_DIR_NAME);
    let legacy = base.join(LEGACY_DIR_NAME);
    if current.exists() || !legacy.is_dir() {
        return current;
    }
    if std::fs::rename(&legacy, &current).is_ok() {
        current
    } else {
        legacy
    }
}

fn adopt_old_webview(old_root: &Path, dir: &Path) {
    let old = old_root.join(WEBVIEW_PROFILE);
    let new = dir.join(WEBVIEW_PROFILE);
    if old.is_dir() && !new.exists() && std::fs::create_dir_all(dir).is_ok() {
        let _ = std::fs::rename(&old, &new);
    }
    if !new.exists() || !old_root.is_dir() {
        return;
    }
    let _ = std::fs::remove_dir_all(&old);
    if std::fs::read_dir(old_root).is_ok_and(|mut d| d.next().is_none()) {
        let _ = std::fs::remove_dir(old_root);
    }
}

fn wants_portable(exe_dir: &Path) -> bool {
    match std::fs::read(exe_dir.join(PORTABLE_MARKER)) {
        Ok(text) => !String::from_utf8_lossy(&text).trim().eq_ignore_ascii_case(PORTABLE_OFF),
        Err(_) => [PORTABLE_DATA_DIR, PORTABLE_NAMED_DIR].iter().any(|d| exe_dir.join(d).join(SETTINGS_DIR).is_dir()),
    }
}

fn portable_dir(exe_dir: &Path, solo: bool) -> PathBuf {
    let plain = exe_dir.join(PORTABLE_DATA_DIR);
    if solo && !plain.join(SETTINGS_DIR).is_dir() {
        return exe_dir.join(PORTABLE_NAMED_DIR);
    }
    plain
}

pub fn set_portable(exe_dir: &Path, solo: bool, on: bool) -> std::io::Result<()> {
    if on {
        let root = portable_dir(exe_dir, solo);
        std::fs::create_dir_all(&root)?;
        if !dir_is_writable(&root) {
            return Err(std::io::ErrorKind::PermissionDenied.into());
        }
    }
    std::fs::write(exe_dir.join(PORTABLE_MARKER), if on { "" } else { PORTABLE_OFF })
}

pub fn dir_is_writable(dir: &Path) -> bool {
    let probe = dir.join(format!(".bm-write-test-{}", std::process::id()));
    let ok = std::fs::write(&probe, b"ok").is_ok();
    let _ = std::fs::remove_file(&probe);
    ok
}

pub fn app_dir() -> Result<PathBuf, String> {
    let d = DataLayout::current().root().to_path_buf();
    if !d.exists() {
        std::fs::create_dir_all(&d).map_err(|e| e.to_string())?;
    }
    Ok(d)
}

pub fn launcher_dir() -> Result<PathBuf, String> {
    let d = app_dir()?.join("launcher");
    std::fs::create_dir_all(&d).map_err(|e| e.to_string())?;
    Ok(d)
}

pub fn launcher_settings_dir() -> Result<PathBuf, String> {
    let d = launcher_dir()?.join("settings");
    std::fs::create_dir_all(&d).map_err(|e| e.to_string())?;
    Ok(d)
}

pub fn launcher_versions_dir() -> Result<PathBuf, String> {
    let d = launcher_dir()?.join("versions");
    std::fs::create_dir_all(&d).map_err(|e| e.to_string())?;
    Ok(d)
}

pub fn launcher_java_vers_root() -> Result<PathBuf, String> {
    let d = launcher_dir()?.join("java").join("vers");
    std::fs::create_dir_all(&d).map_err(|e| e.to_string())?;
    Ok(d)
}

pub fn launcher_config_properties_path() -> Result<PathBuf, String> {
    Ok(launcher_settings_dir()?.join("config.properties"))
}

pub fn launcher_versions_cache_path() -> Result<PathBuf, String> {
    Ok(launcher_versions_dir()?.join("versions_cache.json"))
}

pub fn launcher_version_manifest_v2_path() -> Result<PathBuf, String> {
    Ok(launcher_versions_dir()?.join("version_manifest_v2.json"))
}

pub fn launcher_vanilla_package_cache_dir(version_id: &str) -> Result<PathBuf, String> {
    Ok(launcher_versions_dir()?.join("vanilla").join(version_id))
}

pub fn launcher_cache_dir() -> Result<PathBuf, String> {
    let d = launcher_dir()?.join("cache");
    std::fs::create_dir_all(&d).map_err(|e| e.to_string())?;
    Ok(d)
}

pub fn launcher_logs_dir() -> Result<PathBuf, String> {
    let d = if cfg!(test) {
        std::env::temp_dir().join("bm-launcher-tests").join("logs")
    } else {
        launcher_dir()?.join("logs")
    };
    std::fs::create_dir_all(&d).map_err(|e| e.to_string())?;
    Ok(d)
}

pub fn launcher_instances_dir() -> Result<PathBuf, String> {
    let d = launcher_dir()?.join("instances");
    std::fs::create_dir_all(&d).map_err(|e| e.to_string())?;
    Ok(d)
}

pub fn launcher_instances_manifest_path() -> Result<PathBuf, String> {
    Ok(launcher_instances_dir()?.join("manifest.json"))
}

pub fn launcher_latest_log_path() -> Result<PathBuf, String> {
    Ok(launcher_logs_dir()?.join("latest.log"))
}

pub fn launcher_log_path() -> Result<PathBuf, String> {
    launcher_latest_log_path()
}

pub fn system_java_installations_cache_path() -> Result<PathBuf, String> {
    Ok(launcher_cache_dir()?.join("system_java_installations.json"))
}

fn trimmed_mc_dir(mc_dir: Option<&str>) -> Option<&str> {
    mc_dir.map(str::trim).filter(|s| !s.is_empty())
}

pub fn java_bin_filename() -> &'static str {
    if cfg!(windows) {
        "java.exe"
    } else {
        "java"
    }
}

pub fn path_for_display(path: &Path) -> String {
    let s = path.to_string_lossy();
    let Some(rest) = s.strip_prefix(r"\\?\") else {
        return s.into_owned();
    };
    if let Some(unc) = rest.strip_prefix(r"UNC\") {
        format!(
            r"\\{}",
            unc.trim_start_matches(|c| c == '\\' || c == '/')
        )
    } else {
        rest.to_owned()
    }
}

pub fn normalize_path_str(s: &str) -> String {
    path_for_display(Path::new(s))
}

pub fn resolve_minecraft_data_root(mc_dir_override: Option<&str>) -> Result<PathBuf, String> {
    let layout = DataLayout::current();
    let p = match trimmed_mc_dir(mc_dir_override) {
        Some(s) => layout.resolve_user_path(s),
        None => {
            app_dir()?;
            layout.default_minecraft_root()
        }
    };
    std::fs::create_dir_all(&p).map_err(|e| e.to_string())?;
    Ok(p)
}

pub fn version_home_path(
    version_id: &str,
    mc_dir_override: Option<&str>,
) -> Result<PathBuf, String> {
    let d = resolve_minecraft_data_root(mc_dir_override)?
        .join("home")
        .join(version_id);
    std::fs::create_dir_all(&d).map_err(|e| e.to_string())?;
    Ok(d)
}

pub fn version_jar_path(
    version_id: &str,
    mc_dir_override: Option<&str>,
) -> Result<PathBuf, String> {
    Ok(resolve_minecraft_data_root(mc_dir_override)?
        .join("versions")
        .join(version_id)
        .join(format!("{}.jar", version_id)))
}

pub fn version_json_path(
    version_id: &str,
    mc_dir_override: Option<&str>,
) -> Result<PathBuf, String> {
    Ok(resolve_minecraft_data_root(mc_dir_override)?
        .join("versions")
        .join(version_id)
        .join(format!("{}.json", version_id)))
}

pub fn is_version_installed(
    version_id: &str,
    mc_dir_override: Option<&str>,
) -> Result<bool, String> {
    Ok(version_jar_path(version_id, mc_dir_override)?.exists()
        && version_json_path(version_id, mc_dir_override)?.exists())
}

const COSTUME_MARK: &str = ".bm-costume";

pub fn mark_costume_version(version_id: &str, mc_dir_override: Option<&str>) -> Result<(), String> {
    let dir = resolve_minecraft_data_root(mc_dir_override)?.join("versions").join(version_id);
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    std::fs::write(dir.join(COSTUME_MARK), b"").map_err(|e| e.to_string())
}

pub fn is_costume_version(version_id: &str, mc_dir_override: Option<&str>) -> bool {
    resolve_minecraft_data_root(mc_dir_override)
        .is_ok_and(|root| root.join("versions").join(version_id).join(COSTUME_MARK).exists())
}

pub fn own_costume_version(version_id: &str, mc_dir_override: Option<&str>) -> Result<(), String> {
    if !is_costume_version(version_id, mc_dir_override) {
        return Ok(());
    }
    let dir = resolve_minecraft_data_root(mc_dir_override)?.join("versions").join(version_id);
    std::fs::remove_file(dir.join(COSTUME_MARK)).map_err(|e| e.to_string())
}

pub fn list_installed_version_ids(mc_dir_override: Option<&str>) -> Result<Vec<String>, String> {
    let versions_dir = resolve_minecraft_data_root(mc_dir_override)?.join("versions");
    if !versions_dir.exists() {
        return Ok(Vec::new());
    }
    let mut out = Vec::new();
    for entry in std::fs::read_dir(&versions_dir).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let Some(id) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if is_version_installed(id, mc_dir_override)? && !is_costume_version(id, mc_dir_override) {
            out.push(id.to_string());
        }
    }
    out.sort();
    Ok(out)
}

const LOADER_PROFILE_SUFFIXES: &[&str] = &["-quilt", "-fabric", "-forge", "-neoforge"];

pub(crate) fn installed_loader_leaf_for_base(base_id: &str, installed: &HashSet<&str>) -> bool {
    for suf in LOADER_PROFILE_SUFFIXES {
        let cand = format!("{base_id}{suf}");
        if installed.contains(cand.as_str()) {
            return true;
        }
    }
    false
}

fn home_is_depot_libraries_only(mc_dir_override: Option<&str>, plain_id: &str) -> Result<bool, String> {
    let h = version_home_path(plain_id, mc_dir_override)?;
    if !h.is_dir() {
        return Ok(false);
    }
    const ALLOW: &[&str] = &["libraries", "natives"];
    let mut saw_depot_piece = false;
    for ent in std::fs::read_dir(&h).map_err(|e| e.to_string())? {
        let ent = ent.map_err(|e| e.to_string())?;
        let name = ent.file_name().to_string_lossy().to_string();
        if name.starts_with('.') {
            continue;
        }
        if ALLOW.contains(&name.as_str()) {
            saw_depot_piece = true;
            continue;
        }
        return Ok(false);
    }
    Ok(saw_depot_piece)
}

fn should_hide_plain_base_from_instances_row(
    id: &str,
    mc_dir_override: Option<&str>,
    installed: &HashSet<&str>,
) -> Result<bool, String> {
    if id.ends_with("-quilt")
        || id.ends_with("-fabric")
        || id.ends_with("-forge")
        || id.ends_with("-neoforge")
    {
        return Ok(false);
    }
    if !installed_loader_leaf_for_base(id, installed) {
        return Ok(false);
    }
    home_is_depot_libraries_only(mc_dir_override, id)
}

pub fn list_installed_version_ids_for_instances(mc_dir_override: Option<&str>) -> Result<Vec<String>, String> {
    let all = list_installed_version_ids(mc_dir_override)?;
    let set: HashSet<&str> = all.iter().map(|s| s.as_str()).collect();
    let mut out = Vec::new();
    for id in &all {
        if should_hide_plain_base_from_instances_row(id, mc_dir_override, &set)? {
            continue;
        }
        out.push(id.clone());
    }
    Ok(out)
}

#[derive(Clone)]
pub struct MinecraftPaths {
    root: PathBuf,
}

impl MinecraftPaths {
    pub fn resolve(mc_dir_override: Option<&str>) -> Result<Self, String> {
        Ok(Self {
            root: resolve_minecraft_data_root(mc_dir_override)?,
        })
    }

    pub fn version_json_path(&self, version_id: &str) -> PathBuf {
        self.root
            .join("versions")
            .join(version_id)
            .join(format!("{}.json", version_id))
    }

    pub fn version_jar_path(&self, version_id: &str) -> PathBuf {
        self.root
            .join("versions")
            .join(version_id)
            .join(format!("{}.jar", version_id))
    }

    pub fn version_home_path(&self, version_id: &str) -> PathBuf {
        self.root.join("home").join(version_id)
    }

    pub fn libraries_dir(&self, version_id: &str) -> PathBuf {
        self.version_home_path(version_id).join("libraries")
    }

    pub fn assets_root_dir(&self) -> PathBuf {
        self.root.join("assets")
    }

    pub fn natives_dir(&self, version_id: &str) -> PathBuf {
        self.version_home_path(version_id).join("natives")
    }

    pub fn forge_installer_cache_dir(&self) -> PathBuf {
        self.root.join("versions").join(".forge-cache")
    }

    pub fn neoforge_installer_cache_dir(&self) -> PathBuf {
        self.root.join("versions").join(".neoforge-cache")
    }
}

#[cfg(test)]
mod portable_tests {
    use super::*;

    #[test]
    fn portable_mode_turns_on_and_off_and_keeps_the_worlds() {
        let dir = std::env::temp_dir().join(format!("bm-portable-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join(PORTABLE_DATA_DIR)).unwrap();
        assert!(!wants_portable(&dir));
        set_portable(&dir, false, true).unwrap();
        assert!(wants_portable(&dir));
        let world = dir.join(PORTABLE_DATA_DIR).join(SETTINGS_DIR).join("level.dat");
        std::fs::create_dir_all(world.parent().unwrap()).unwrap();
        std::fs::write(&world, b"x").unwrap();
        set_portable(&dir, false, false).unwrap();
        assert!(!wants_portable(&dir));
        assert!(world.is_file());
        std::fs::remove_file(dir.join(PORTABLE_MARKER)).unwrap();
        assert!(wants_portable(&dir));
        let _ = std::fs::remove_dir_all(&dir);
    }
}

#[cfg(test)]
mod portable_dir_tests {
    use super::*;

    #[test]
    fn folder_has_a_clear_name_and_an_older_one_is_kept() {
        let dir = std::env::temp_dir().join(format!("bm-portable-dir-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join(PORTABLE_DATA_DIR)).unwrap();
        assert_eq!(portable_dir(&dir, true), dir.join(PORTABLE_NAMED_DIR));
        assert_eq!(portable_dir(&dir, false), dir.join(PORTABLE_DATA_DIR));
        assert!(!wants_portable(&dir));
        std::fs::create_dir_all(dir.join(PORTABLE_NAMED_DIR).join(SETTINGS_DIR)).unwrap();
        assert!(wants_portable(&dir));
        std::fs::create_dir_all(dir.join(PORTABLE_DATA_DIR).join(SETTINGS_DIR)).unwrap();
        assert_eq!(portable_dir(&dir, true), dir.join(PORTABLE_DATA_DIR));
        let _ = std::fs::remove_dir_all(&dir);
    }
}

#[cfg(test)]
mod legacy_dir_tests {
    use super::*;

    #[test]
    fn moves_old_folder_once_and_keeps_new_one() {
        let base = std::env::temp_dir().join(format!("bm-legacy-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(base.join(LEGACY_DIR_NAME).join("launcher")).unwrap();
        std::fs::write(base.join(LEGACY_DIR_NAME).join("launcher").join("a.txt"), b"x").unwrap();
        let got = adopt_legacy_dir(&base);
        assert_eq!(got, base.join(STANDARD_DIR_NAME));
        assert!(got.join("launcher").join("a.txt").is_file());
        assert!(!base.join(LEGACY_DIR_NAME).exists());
        std::fs::create_dir_all(base.join(LEGACY_DIR_NAME)).unwrap();
        assert_eq!(adopt_legacy_dir(&base), base.join(STANDARD_DIR_NAME));
        assert!(base.join(LEGACY_DIR_NAME).exists());
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn moves_old_webview_profile_and_cleans_up() {
        let base = std::env::temp_dir().join(format!("bm-webview-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let old_root = base.join(LEGACY_IDENTIFIER);
        std::fs::create_dir_all(old_root.join(WEBVIEW_PROFILE).join("Default")).unwrap();
        std::fs::write(old_root.join(WEBVIEW_PROFILE).join("Default").join("ls"), b"x").unwrap();
        let dir = base.join("BMLauncher").join(WEBVIEW_DIR);
        adopt_old_webview(&old_root, &dir);
        assert!(dir.join(WEBVIEW_PROFILE).join("Default").join("ls").is_file());
        assert!(!old_root.exists());
        adopt_old_webview(&old_root, &dir);
        assert!(dir.join(WEBVIEW_PROFILE).join("Default").join("ls").is_file());
        let _ = std::fs::remove_dir_all(&base);
    }
}
