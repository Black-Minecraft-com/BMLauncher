use std::path::{Path, PathBuf};

use crate::launcher::instance_prefs::{InstancePrefs, JavaOverride};
use crate::launcher::launch_tweaks::LaunchTweaks;
use crate::launcher::packs;

use super::mods::mods_dir;

const CONFIG_COPIES: &str = "backups/config";
const PACK_COPIES: &str = "backups/packs";
const SWITCHES: &[(&str, &str, &str)] = &[
    ("config/iris.properties", "enableShaders=true", "enableShaders=false"),
    ("config/oculus.properties", "enableShaders=true", "enableShaders=false"),
];

fn plain(file: &str) -> Result<&str, String> {
    let bad = file.is_empty() || file.contains("..") || file.contains(['/', '\\', ':']) || !file.to_ascii_lowercase().ends_with(".jar");
    if bad { Err("Странное имя файла".into()) } else { Ok(file) }
}

fn off_name(dir: &Path, file: &str) -> PathBuf {
    let mut to = dir.join(format!("{file}.disabled"));
    let stem = &file[..file.len() - ".jar".len()];
    let mut n = 2;
    while to.exists() {
        to = dir.join(format!("{stem}-{n}.jar.disabled"));
        n += 1;
    }
    to
}

pub(super) fn disable_mods(game_dir: &Path, files: &[String]) -> Result<(), String> {
    let dir = mods_dir(game_dir);
    let mut moved: Vec<(PathBuf, PathBuf)> = Vec::new();
    for file in files {
        let from = dir.join(plain(file)?);
        if !from.is_file() {
            continue;
        }
        let to = off_name(&dir, file);
        if let Err(e) = std::fs::rename(&from, &to) {
            for (was, now) in moved.iter().rev() {
                let _ = std::fs::rename(now, was);
            }
            return Err(format!("Не получилось выключить «{file}»: {e}"));
        }
        moved.push((from, to));
    }
    if moved.is_empty() { Err("Этого мода уже нет в сборке".into()) } else { Ok(()) }
}

pub(super) fn reset_config(game_dir: &Path, path: &str) -> Result<(), String> {
    let inside = path.strip_prefix("config/").filter(|p| !p.is_empty() && !p.contains("..") && !p.contains(['\\', ':']));
    let Some(inside) = inside else {
        return Err("Странный путь к настройкам".into());
    };
    let from = game_dir.join(path);
    if !from.is_file() {
        return Err("Этого файла настроек уже нет".into());
    }
    let stamp = chrono::Local::now().format("%Y-%m-%d_%H-%M-%S").to_string();
    let to = game_dir.join(CONFIG_COPIES).join(stamp).join(inside);
    std::fs::create_dir_all(to.parent().unwrap_or(game_dir)).map_err(|e| e.to_string())?;
    std::fs::rename(&from, &to).map_err(|e| format!("Не получилось убрать старые настройки: {e}"))
}

pub(super) fn shader_switch(game_dir: &Path) -> Option<(PathBuf, String)> {
    SWITCHES.iter().find_map(|(file, on, off)| {
        let path = game_dir.join(file);
        let text = std::fs::read_to_string(&path).ok()?;
        text.contains(on).then(|| (path, text.replace(on, off)))
    })
}

pub(super) fn disable_shaders(game_dir: &Path) -> Result<(), String> {
    let (path, text) = shader_switch(game_dir).ok_or("Шейдеры уже выключены")?;
    std::fs::write(path, text).map_err(|e| e.to_string())
}

pub(super) fn fix_pack(game_dir: &Path, game: &str, file: &str) -> Result<(), String> {
    packs::mend(&game_dir.join("resourcepacks").join(file), &game_dir.join(PACK_COPIES))?;
    packs::enable(game_dir, game, file).map(|_| ())
}

pub(super) fn disable_pack(game_dir: &Path, file: &str) -> Result<(), String> {
    if packs::disable(game_dir, file)? { Ok(()) } else { Err("Этот ресурс-пак уже выключен".into()) }
}

pub(super) fn set_memory(prefs: &mut InstancePrefs, common: &LaunchTweaks, mb: u32) {
    let java = prefs.overrides.java.get_or_insert_with(|| JavaOverride {
        memory_mb: None,
        gc: common.gc.clone(),
        prealloc: common.prealloc,
        utf8: common.utf8,
    });
    java.memory_mb = Some(mb);
}

pub(super) fn set_java(prefs: &mut InstancePrefs, least: Option<u32>) {
    prefs.java_path = None;
    prefs.java_auto = true;
    prefs.java_min = least.filter(|v| *v > 8);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn own_memory_keeps_other_java_settings() {
        let common = LaunchTweaks { gc: "zgc".into(), utf8: true, ..LaunchTweaks::default() };
        let mut p = InstancePrefs::default();
        set_memory(&mut p, &common, 6144);
        let java = p.overrides.java.clone().unwrap();
        assert_eq!((java.memory_mb, java.gc.as_str(), java.utf8), (Some(6144), "zgc", true));
        p.overrides.java.as_mut().unwrap().gc = "g1".into();
        set_memory(&mut p, &common, 8192);
        assert_eq!(p.overrides.java.unwrap().gc, "g1");
    }

    #[test]
    fn java_choice_is_released() {
        let mut p = InstancePrefs { java_path: Some("C:/java8".into()), java_min: Some(17), ..InstancePrefs::default() };
        set_java(&mut p, Some(21));
        assert!(p.java_auto);
        assert_eq!((p.java_path.as_deref(), p.java_min), (None, Some(21)));
        set_java(&mut p, Some(8));
        assert_eq!(p.java_min, None);
    }

    #[test]
    fn strange_paths_are_refused() {
        let dir = Path::new("no-such-dir");
        for bad in ["config/../options.txt", "options.txt", "config/", "config/C:x"] {
            assert!(reset_config(dir, bad).is_err());
        }
        assert!(disable_mods(dir, &["../a.jar".into()]).is_err());
    }
}
