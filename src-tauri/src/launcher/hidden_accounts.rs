use crate::launcher::account_store;
use crate::launcher::home::{self, HomePersist};

const ACCOUNT: &str = "acc:";
const NICK: &str = "nick:";
const DOTS: &str = "•••••";

pub fn known_key(key: &str) -> bool {
    key.strip_prefix(ACCOUNT)
        .or_else(|| key.strip_prefix(NICK))
        .is_some_and(|name| (1..=64).contains(&name.len()) && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-'))
}

fn name_of(key: &str) -> Option<String> {
    match key.strip_prefix(NICK) {
        Some(nick) => Some(nick.to_string()),
        None => account_store::get(key.strip_prefix(ACCOUNT)?).map(|a| a.name),
    }
}

fn is_secret(home: &HomePersist, name: &str, find: impl Fn(&str) -> Option<String>) -> bool {
    home.hidden_accounts.iter().any(|key| find(key).is_none_or(|hidden| hidden.eq_ignore_ascii_case(name.trim())))
}

pub fn secret(home: &HomePersist, name: &str) -> bool {
    is_secret(home, name, name_of)
}

pub fn mask(text: String) -> String {
    let Ok(home) = home::load_home() else { return text };
    let names: Vec<String> = home.hidden_accounts.iter().filter_map(|key| name_of(key)).collect();
    cover(text, &names)
}

fn cover(text: String, names: &[String]) -> String {
    let mut names: Vec<&String> = names.iter().filter(|n| n.len() >= 3).collect();
    names.sort_by_key(|n| std::cmp::Reverse(n.len()));
    names.into_iter().fold(text, |text, name| crate::launcher::game_log::replace_ignore_ascii_case(&text, name, DOTS))
}

#[tauri::command]
pub fn account_hide(key: String, on: bool) -> Result<(), String> {
    if !known_key(&key) {
        return Err("Не понял, какой аккаунт скрыть".into());
    }
    home::set_account_hidden(&key, on)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hidden_nick_is_covered_in_any_case_and_never_half() {
        let names = ["Stream".to_string(), "StreamCat".to_string()];
        assert_eq!(cover("Setting user: streamcat, STREAM".into(), &names), "Setting user: •••••, •••••");
    }

    #[test]
    fn unknown_hidden_account_hides_every_name() {
        let home = HomePersist { hidden_accounts: vec!["acc:gone".into()], ..HomePersist::default() };
        assert!(is_secret(&home, "Steve", |_| None));
        assert!(!is_secret(&home, "Steve", |_| Some("Alex".into())));
        assert!(is_secret(&home, "alex", |_| Some("Alex".into())));
    }

    #[test]
    fn strange_keys_are_refused() {
        assert!(known_key("nick:Cool_Cat") && known_key("acc:0f-aa"));
        assert!(!known_key("nick:") && !known_key("Cool") && !known_key("nick:a,b") && !known_key("nick:a\nb"));
    }
}
