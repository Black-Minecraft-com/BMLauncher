use crate::launcher::cosmetics;
use crate::launcher::instance_prefs::{InstancePrefs, InstancePrefsStore};
use crate::launcher::launcher_log;

pub const LOCKED: &str = "Сборка под замком — она только для игры. Открой замок, чтобы что-то поставить, удалить или поменять.";

pub fn is_locked(row_id: &str) -> bool {
    InstancePrefsStore::get(row_id.trim()).locked
}

pub fn guard(row_id: &str) -> Result<(), String> {
    guard_files::<&str>(row_id, &[])
}

pub fn guard_identity(row_id: &str) -> Result<(), String> {
    identity_allowed(&InstancePrefsStore::get(row_id.trim()))
}

fn identity_allowed(prefs: &InstancePrefs) -> Result<(), String> {
    if prefs.locked {
        Err(LOCKED.into())
    } else {
        Ok(())
    }
}

pub fn guard_files<S: AsRef<str>>(row_id: &str, files: &[S]) -> Result<(), String> {
    if allows(is_locked(row_id), files) {
        Ok(())
    } else {
        Err(LOCKED.into())
    }
}

pub fn set(row_id: &str, locked: bool) -> Result<InstancePrefs, String> {
    let prefs = InstancePrefsStore::update(row_id, |p| p.locked = locked)?;
    let state = if locked { "закрыт" } else { "открыт" };
    launcher_log::append_line(&format!("Замок сборки {}: {state}", row_id.trim()));
    Ok(prefs)
}

fn allows<S: AsRef<str>>(locked: bool, files: &[S]) -> bool {
    !locked || (!files.is_empty() && files.iter().all(|f| cosmetics::is_our_mod(file_name(f.as_ref()))))
}

fn file_name(path: &str) -> &str {
    path.rsplit(['/', '\\']).next().unwrap_or(path)
}

#[cfg(test)]
mod tests {
    use super::{allows, identity_allowed, LOCKED};
    use crate::launcher::instance_prefs::InstancePrefs;

    #[test]
    fn closed_lock_refuses_renaming_and_changing_the_icon() {
        let locked = InstancePrefs { locked: true, ..InstancePrefs::default() };
        assert_eq!(identity_allowed(&locked), Err(LOCKED.to_string()));
        assert!(identity_allowed(&InstancePrefs::default()).is_ok());
    }

    #[test]
    fn open_lock_lets_everything_through() {
        assert!(allows::<&str>(false, &[]));
        assert!(allows(false, &["mods/sodium-0.6.jar"]));
    }

    #[test]
    fn closed_lock_refuses_deleting_the_instance_or_its_files() {
        assert!(!allows::<&str>(true, &[]));
        assert!(!allows(true, &["mods/sodium-0.6.jar"]));
        assert!(!allows(true, &["saves/World"]));
        assert!(!allows(true, &["mods/bm-cosmetics-1.4.3.jar", "mods/sodium-0.6.jar"]));
    }

    #[test]
    fn closed_lock_refuses_installing_new_content() {
        assert!(!allows(true, &["mods/sodium-0.6.jar"]));
        assert!(!allows(true, &["resourcepacks/faithful.zip"]));
        assert!(!allows(true, &["shaderpacks/complementary.zip"]));
        assert!(!allows(true, &["saves/World/datapacks/terralith.zip"]));
    }

    #[test]
    fn closed_lock_refuses_switching_mods_on_and_off() {
        assert!(!allows(true, &["mods/sodium-0.6.jar.disabled"]));
        assert!(!allows(true, &["mods/sodium-0.6.jar", "mods/sodium-0.6.jar.disabled"]));
    }

    #[test]
    fn closed_lock_still_lets_our_cosmetics_mod_update() {
        assert!(allows(true, &["mods/bm-cosmetics-1.4.3.jar"]));
        assert!(allows(true, &["mods\\blau-cosmetics-1.2.jar.disabled"]));
        assert!(allows(true, &["bm-cosmetics-fabric-1.4.3.jar"]));
    }
}
