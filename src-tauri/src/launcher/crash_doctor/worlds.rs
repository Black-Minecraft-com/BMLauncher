use std::path::Path;

fn folder_in_path(l: &str) -> Option<String> {
    let l = l.replace('\\', "/");
    let rest = &l[l.find("saves/")? + "saves/".len()..];
    Some(rest[..rest.find('/')?].to_string())
}

fn folder_in_level(l: &str) -> Option<String> {
    let rest = &l[l.find("ServerLevel[")? + "ServerLevel[".len()..];
    Some(rest[..rest.find(']')?].to_string())
}

fn newest(saves: &Path) -> Option<String> {
    std::fs::read_dir(saves)
        .ok()?
        .flatten()
        .filter(|e| e.path().join("level.dat").is_file())
        .filter_map(|e| Some((e.path().join("level.dat").metadata().ok()?.modified().ok()?, e.file_name().to_string_lossy().into_owned())))
        .max_by_key(|(when, _)| *when)
        .map(|(_, name)| name)
}

pub(super) fn which(game_dir: &Path, lines: &[String]) -> Option<String> {
    let saves = game_dir.join("saves");
    let real = |name: &String| !name.is_empty() && !name.contains("..") && saves.join(name).join("level.dat").is_file();
    lines
        .iter()
        .rev()
        .find_map(|l| folder_in_path(l).filter(real))
        .or_else(|| lines.iter().rev().find_map(|l| folder_in_level(l).filter(real)))
        .or_else(|| newest(&saves))
}
