use std::path::Path;

use crate::launcher::game_options::GameOptions;

use super::formats::{Format, Side, wanted};
use super::look::look;

const CHOSEN: &str = "resourcePacks";
const ALLOWED: &str = "incompatibleResourcePacks";
const PREFIX: &str = "file/";
const FIRST_WITH_PREFIX: Format = (4, 0);

fn read_list(options: &GameOptions, key: &str) -> Result<Option<Vec<String>>, String> {
    let unclear = |_| "В настройках игры непонятный список ресурспаков, его не трогаю".to_string();
    options.get(key).map(|raw| serde_json::from_str(raw).map_err(unclear)).transpose()
}

fn write_list(options: &mut GameOptions, key: &str, list: &[String]) -> Result<(), String> {
    options.put(key, serde_json::to_string(list).map_err(|e| e.to_string())?);
    Ok(())
}

fn is_same(entry: &str, file: &str) -> bool {
    entry.strip_prefix(PREFIX).unwrap_or(entry) == file
}

fn put_on(options: &mut GameOptions, file: &str, game: Option<Format>, fits: bool) -> Result<bool, String> {
    let old_game = game.is_some_and(|g| g < FIRST_WITH_PREFIX);
    let entry = if old_game { file.to_string() } else { format!("{PREFIX}{file}") };
    let start = || if old_game { Vec::new() } else { vec!["vanilla".to_string()] };
    let mut chosen = read_list(options, CHOSEN)?.unwrap_or_else(start);
    let before = read_list(options, ALLOWED)?.unwrap_or_default();
    let mut allowed: Vec<String> = before.iter().filter(|p| !is_same(p, file)).cloned().collect();
    if !fits {
        allowed.push(entry.clone());
    }
    let known = chosen.contains(&entry);
    if known && allowed == before {
        return Ok(false);
    }
    if !known {
        chosen.retain(|p| !is_same(p, file));
        chosen.push(entry);
    }
    write_list(options, CHOSEN, &chosen)?;
    if allowed != before {
        write_list(options, ALLOWED, &allowed)?;
    }
    Ok(!known)
}

pub(crate) fn enable(game_dir: &Path, game: &str, file: &str) -> Result<bool, String> {
    let format = wanted(game, Side::Resource);
    let seen = look(&game_dir.join("resourcepacks").join(file)).map_err(|_| "Этот ресурс-пак не читается, скачай его ещё раз".to_string())?;
    let fits = format.zip(seen.range).is_none_or(|(g, r)| r.fits(g));
    let mut options = GameOptions::read(game_dir).unwrap_or_else(|| GameOptions::from_lines(Vec::new()));
    let turned = put_on(&mut options, file, format, fits)?;
    options.write(game_dir)?;
    Ok(turned)
}

pub(crate) fn will_be_dropped(game_dir: &Path, game: &str, file: &str) -> bool {
    let misfit = || Some(!look(&game_dir.join("resourcepacks").join(file)).ok()?.range?.fits(wanted(game, Side::Resource)?));
    let allowed = GameOptions::read(game_dir).and_then(|o| read_list(&o, ALLOWED).ok().flatten()).unwrap_or_default();
    !allowed.iter().any(|p| is_same(p, file)) && misfit() == Some(true)
}

pub(crate) fn active(game_dir: &Path) -> Vec<String> {
    let chosen = GameOptions::read(game_dir).and_then(|o| read_list(&o, CHOSEN).ok().flatten()).unwrap_or_default();
    let dir = game_dir.join("resourcepacks");
    let own = |n: &String| match n.strip_prefix(PREFIX) {
        Some(file) => Some(file.to_string()),
        None => (!n.is_empty() && !n.contains(['/', '\\', ':']) && dir.join(n).exists()).then(|| n.clone()),
    };
    chosen.iter().filter_map(own).collect()
}

pub(crate) fn disable(game_dir: &Path, file: &str) -> Result<bool, String> {
    let Some(mut options) = GameOptions::read(game_dir) else { return Ok(false) };
    let Some(mut chosen) = read_list(&options, CHOSEN)? else { return Ok(false) };
    let before = chosen.len();
    chosen.retain(|p| !is_same(p, file));
    if chosen.len() == before {
        return Ok(false);
    }
    write_list(&mut options, CHOSEN, &chosen)?;
    options.write(game_dir)?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn options(chosen: &str, allowed: &str) -> GameOptions {
        GameOptions::from_lines(vec![(CHOSEN.into(), chosen.into()), (ALLOWED.into(), allowed.into())])
    }

    #[test]
    fn pack_for_another_version_is_allowed_by_name() {
        let mut o = options(r#"["vanilla"]"#, "[]");
        assert_eq!(put_on(&mut o, "Old.zip", Some((34, 0)), false), Ok(true));
        assert_eq!(o.get(CHOSEN), Some(r#"["vanilla","file/Old.zip"]"#));
        assert_eq!(o.get(ALLOWED), Some(r#"["file/Old.zip"]"#));
        assert_eq!(put_on(&mut o, "Old.zip", Some((34, 0)), false), Ok(false));
        assert_eq!(put_on(&mut o, "Old.zip", Some((15, 0)), true), Ok(false));
        assert_eq!(o.get(ALLOWED), Some("[]"));
    }

    #[test]
    fn old_games_write_the_plain_name() {
        let mut o = options("[]", "[]");
        assert_eq!(put_on(&mut o, "Pack.zip", Some((3, 0)), true), Ok(true));
        assert_eq!(o.get(CHOSEN), Some(r#"["Pack.zip"]"#));
        let mut o = options("oops", "[]");
        assert!(put_on(&mut o, "Pack.zip", Some((3, 0)), true).is_err());
    }
}
