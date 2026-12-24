use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use tauri::AppHandle;

use crate::launcher::cosmetics::Owner;
use crate::launcher::home::HomePersist;
use crate::launcher::loader_version::LoaderKind;
use crate::launcher::vanilla_launch::LaunchAuth;
use crate::launcher::{cosmetics, cosmetics_mod, install_control, launcher_log, loader_upgrade, official_vanilla, paths, vanilla_install};

static SKIP_ONCE: AtomicBool = AtomicBool::new(false);
static TRIED: Mutex<BTreeSet<String>> = Mutex::new(BTreeSet::new());

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Reason {
    Install,
    Refresh,
    Unsupported,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CostumeOffer {
    pub version: String,
    pub reason: Reason,
    pub skin: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Answer {
    Dress,
    Skip,
    Once,
}

pub enum Step {
    Launch { version: String, over: bool },
    Ask(CostumeOffer),
}

#[derive(Debug, Default, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct Memo {
    agreed: bool,
    skipped: BTreeSet<String>,
    warned: BTreeSet<String>,
}

#[derive(Debug, PartialEq)]
enum Verdict {
    Plain,
    Dress { version: String, refresh: bool },
    Ask(Reason),
}

fn memo_path() -> Result<PathBuf, String> {
    Ok(paths::launcher_settings_dir()?.join("costume.json"))
}

fn read_memo() -> Memo {
    memo_path()
        .ok()
        .and_then(|file| std::fs::read_to_string(file).ok())
        .and_then(|raw| serde_json::from_str(&raw).ok())
        .unwrap_or_default()
}

fn save_memo(memo: &Memo) -> Result<(), String> {
    let text = serde_json::to_string_pretty(memo).map_err(|e| e.to_string())?;
    cosmetics::write_atomic(&memo_path()?, text.as_bytes())
}

fn decide(visible: bool, memo: &Memo, version: &str, supports: impl Fn(&str) -> bool, old_loader: impl Fn(&str) -> bool) -> Verdict {
    if !visible || memo.skipped.contains(version) {
        return Verdict::Plain;
    }
    let plain = official_vanilla::loader_base_game_id(version).is_none();
    let target = if plain && !supports(version) { format!("{version}-fabric") } else { version.to_string() };
    if !supports(&target) {
        return if memo.warned.contains(version) { Verdict::Plain } else { Verdict::Ask(Reason::Unsupported) };
    }
    let over = target != version;
    let refresh = old_loader(&target);
    if !over && !refresh {
        return Verdict::Plain;
    }
    if !memo.agreed {
        return Verdict::Ask(if over { Reason::Install } else { Reason::Refresh });
    }
    Verdict::Dress { version: target, refresh }
}

fn old_loader(version: &str, mc: Option<&str>) -> bool {
    let Some(kind) = cosmetics_mod::loader_of(version).filter(|kind| matches!(kind, LoaderKind::Fabric | LoaderKind::Quilt)) else {
        return false;
    };
    let profile = paths::version_json_path(version, mc)
        .ok()
        .and_then(|path| std::fs::read_to_string(path).ok())
        .and_then(|raw| serde_json::from_str::<Value>(&raw).ok());
    let loader = profile.and_then(|profile| kind.installed_version(&profile));
    loader.is_some_and(|loader| cosmetics::loader_too_old(version, &loader))
}

async fn install(app: &AppHandle, version: &str, refresh: bool, home: &HomePersist) -> Result<(), String> {
    let mc = home.minecraft_directory.as_deref();
    if refresh {
        loader_upgrade::upgrade(app, version).await?;
        return if old_loader(version, mc) { Err("загрузчик модов не обновился".into()) } else { Ok(()) };
    }
    if official_vanilla::all_minecraft_profiles_present(version, mc)? {
        return Ok(());
    }
    if !paths::is_version_installed(version, mc)? {
        paths::mark_costume_version(version, mc)?;
    }
    vanilla_install::ensure_vanilla_client(app, version, home).await
}

async fn dress(app: &AppHandle, version: &str, refresh: bool, home: &HomePersist) -> Result<(), String> {
    cosmetics_mod::bring(app, version).await?;
    install(app, version, refresh, home).await
}

fn borrow_skin(owner: &Owner, auth: &LaunchAuth) -> bool {
    match cosmetics::lend_skin(owner, auth) {
        Ok(true) => {
            launcher_log::append_line("Скин: интернета нет, беру скин аккаунта с диска");
            true
        }
        Ok(false) => false,
        Err(e) => {
            launcher_log::append_line(&format!("Скин: скин аккаунта с диска не взялся — {e}"));
            false
        }
    }
}

fn hidden_target(memo: &Memo, version: &str, supports: impl Fn(&str) -> bool) -> Option<String> {
    let agreed = Memo { agreed: true, ..memo.clone() };
    match decide(true, &agreed, version, supports, |_| false) {
        Verdict::Dress { version, .. } => Some(version),
        _ => None,
    }
}

fn at_hand(version: &str, mc: Option<&str>) -> bool {
    cosmetics_mod::stored(version).is_some() && official_vanilla::all_minecraft_profiles_present(version, mc).unwrap_or(false) && !old_loader(version, mc)
}

async fn prepare_ahead(app: &AppHandle, version: &str, home: &HomePersist) -> Result<(), String> {
    if let Err(e) = cosmetics_mod::refresh(false).await {
        launcher_log::append_line(&format!("Скин: запас для игры без интернета не готов — {e}"));
        return Ok(());
    }
    let mc = home.minecraft_directory.as_deref();
    let Some(target) = hidden_target(&read_memo(), version, cosmetics_mod::supports).filter(|target| !at_hand(target, mc)) else {
        return Ok(());
    };
    if !TRIED.lock().map(|mut tried| tried.insert(target.clone())).unwrap_or(false) {
        return Ok(());
    }
    match dress(app, &target, false, home).await {
        Ok(()) => launcher_log::append_line(&format!("Скин: {target} готова, скин аккаунта будет и без интернета")),
        Err(e) if install_control::cancel_requested() => return Err(e),
        Err(e) => launcher_log::append_line(&format!("Скин: запас {target} не скачался — {e}")),
    }
    Ok(())
}

pub async fn step(app: &AppHandle, version: &str, home: &HomePersist, nick: &str, auth: &LaunchAuth, can_ask: bool) -> Result<Step, String> {
    let plain = || Step::Launch { version: version.to_string(), over: false };
    let lent = borrow_skin(&Owner::of_auth(auth)?, auth);
    if SKIP_ONCE.load(Ordering::SeqCst) {
        return Ok(plain());
    }
    let mc = home.minecraft_directory.as_deref();
    if auth.unplugged {
        let target = lent.then(|| hidden_target(&read_memo(), version, cosmetics_mod::supports)).flatten().filter(|target| at_hand(target, mc));
        return Ok(target.map_or_else(plain, |version| Step::Launch { version, over: true }));
    }
    let owner = Owner::of_launch(home, nick)?;
    if let Err(e) = cosmetics::ensure_skin(&owner) {
        launcher_log::append_line(&format!("Скин: «Коготь» не надет — {e}"));
    }
    let skin = !cosmetics::visible(&owner);
    let ask = |reason| if can_ask { Step::Ask(CostumeOffer { version: version.to_string(), reason, skin }) } else { plain() };
    let visible = cosmetics::dressed(&owner);
    if !visible && auth.uuid.is_some() {
        prepare_ahead(app, version, home).await?;
        return Ok(plain());
    }
    let memo = read_memo();
    if visible && !memo.skipped.contains(version) {
        if let Err(e) = cosmetics_mod::refresh(true).await {
            launcher_log::append_line(&format!("Костюм: не узнал, какой мод нужен — {e}"));
            return Ok(ask(Reason::Failed));
        }
    }
    match decide(visible, &memo, version, cosmetics_mod::supports, |id| old_loader(id, mc)) {
        Verdict::Plain if visible && !memo.skipped.contains(version) => match cosmetics_mod::bring(app, version).await {
            Ok(()) => Ok(plain()),
            Err(e) => {
                launcher_log::append_line(&format!("Костюм: мод для {version} не скачался — {e}"));
                Ok(ask(Reason::Failed))
            }
        },
        Verdict::Plain => Ok(plain()),
        Verdict::Ask(reason) => Ok(ask(reason)),
        Verdict::Dress { version: target, refresh } => match dress(app, &target, refresh, home).await {
            Ok(()) => {
                launcher_log::append_line(&format!("Костюм: {version} запускаю через {target}"));
                Ok(Step::Launch { over: target != version, version: target })
            }
            Err(e) if install_control::cancel_requested() => Err(e),
            Err(e) => {
                launcher_log::append_line(&format!("Костюм: не вышло подготовить {target} — {e}"));
                Ok(ask(Reason::Failed))
            }
        },
    }
}

pub fn launching() {
    SKIP_ONCE.store(false, Ordering::SeqCst);
}

pub fn mods_dir(game_dir: &Path, over: bool) -> PathBuf {
    if over {
        game_dir.join(".bm-costume").join("mods")
    } else {
        game_dir.join("mods")
    }
}

pub fn outfit_changed() {
    let mut memo = read_memo();
    if !memo.skipped.is_empty() {
        memo.skipped.clear();
        let _ = save_memo(&memo);
    }
}

#[tauri::command]
pub fn costume_answer(version: String, reason: String, answer: Answer) -> Result<(), String> {
    launcher_log::append_line(&format!("Костюм: ответ для {version} ({reason}) — {answer:?}"));
    let mut memo = read_memo();
    match answer {
        Answer::Dress => memo.agreed = true,
        Answer::Once => {
            SKIP_ONCE.store(true, Ordering::SeqCst);
            return Ok(());
        }
        Answer::Skip if reason == "unsupported" => {
            memo.warned.insert(version);
        }
        Answer::Skip => {
            memo.skipped.insert(version);
        }
    }
    save_memo(&memo)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plain_build_borrows_fabric_for_the_skin_unless_told_not_to() {
        let memo = Memo::default();
        assert_eq!(hidden_target(&memo, "26.3", known).as_deref(), Some("26.3-fabric"));
        assert_eq!(hidden_target(&memo, "1.21.1-neoforge", known), None);
        assert_eq!(hidden_target(&memo, "1.7.10", known), None);
        let skipped = Memo { skipped: ["26.3".to_string()].into(), ..Default::default() };
        assert_eq!(hidden_target(&skipped, "26.3", known), None);
    }

    fn fresh(_: &str) -> bool {
        false
    }

    fn known(version: &str) -> bool {
        ["1.20.1-fabric", "1.20.1-forge", "1.21.1-neoforge", "26.3-fabric", "26.4-fabric"].contains(&version)
    }

    fn agreed() -> Memo {
        Memo { agreed: true, ..Default::default() }
    }

    fn dress(version: &str, refresh: bool) -> Verdict {
        Verdict::Dress { version: version.into(), refresh }
    }

    #[test]
    fn vanilla_is_offered_once_then_dressed_silently() {
        assert_eq!(decide(true, &Memo::default(), "26.4", known, fresh), Verdict::Ask(Reason::Install));
        assert_eq!(decide(true, &agreed(), "26.4", known, fresh), dress("26.4-fabric", false));
        assert_eq!(decide(true, &agreed(), "1.20.1", known, fresh), dress("1.20.1-fabric", false));
    }

    #[test]
    fn nothing_happens_without_an_outfit_or_after_a_refusal() {
        assert_eq!(decide(false, &agreed(), "26.4", known, fresh), Verdict::Plain);
        let memo = Memo { skipped: BTreeSet::from(["26.4".to_string()]), ..agreed() };
        assert_eq!(decide(true, &memo, "26.4", known, fresh), Verdict::Plain);
        assert_eq!(decide(true, &memo, "26.3", known, fresh), dress("26.3-fabric", false));
    }

    #[test]
    fn fabric_only_needs_a_fresh_loader() {
        assert_eq!(decide(true, &Memo::default(), "26.4-fabric", known, fresh), Verdict::Plain);
        assert_eq!(decide(true, &Memo::default(), "26.4-fabric", known, |_| true), Verdict::Ask(Reason::Refresh));
        assert_eq!(decide(true, &agreed(), "26.4-fabric", known, |_| true), dress("26.4-fabric", true));
        assert_eq!(decide(true, &agreed(), "26.4", known, |_| true), dress("26.4-fabric", true));
    }

    #[test]
    fn modded_builds_launch_as_they_are() {
        for version in ["1.20.1-forge", "1.21.1-neoforge"] {
            assert_eq!(decide(true, &Memo::default(), version, known, fresh), Verdict::Plain, "{version}");
            assert!(!old_loader(version, None), "{version}");
        }
    }

    #[test]
    fn unsupported_is_said_once_per_version() {
        for version in ["1.12.2", "1.20.4-neoforge", "1.12.2-forge", "1.20.1-quilt", "1.12.2-fabric"] {
            assert_eq!(decide(true, &agreed(), version, known, fresh), Verdict::Ask(Reason::Unsupported), "{version}");
            let memo = Memo { warned: BTreeSet::from([version.to_string()]), ..agreed() };
            assert_eq!(decide(true, &memo, version, known, fresh), Verdict::Plain, "{version}");
        }
    }

    #[test]
    fn borrowed_game_folder_keeps_its_mods_untouched() {
        let game = Path::new("game");
        assert_eq!(mods_dir(game, false), game.join("mods"));
        assert_ne!(mods_dir(game, true), game.join("mods"));
    }
}
