use std::collections::HashMap;
use std::path::Path;

use fastnbt::Value;

fn entry(name: &str, ip: &str) -> Value {
    let mut map = HashMap::new();
    map.insert("name".to_string(), Value::String(name.to_string()));
    map.insert("ip".to_string(), Value::String(ip.to_string()));
    Value::Compound(map)
}

pub(crate) fn same_server(a: &str, b: &str) -> bool {
    fn norm(s: &str) -> String {
        let s = s.trim().to_ascii_lowercase();
        let (host, port) = match s.rsplit_once(':') {
            Some((h, p)) if !h.contains(':') && p.parse::<u16>().is_ok() => (h.to_string(), p.to_string()),
            _ => (s.clone(), "25565".to_string()),
        };
        format!("{}:{}", host.trim_end_matches('.'), port)
    }
    norm(a) == norm(b)
}

pub fn remember(game_dir: &Path, name: &str, ip: &str) -> Result<bool, String> {
    let ip = ip.trim();
    if ip.is_empty() {
        return Ok(false);
    }
    let name = if name.trim().is_empty() { ip } else { name.trim() };
    let path = game_dir.join("servers.dat");
    let raw = std::fs::read(&path).unwrap_or_default();
    let mut root = if raw.is_empty() {
        Value::Compound(HashMap::new())
    } else {
        match fastnbt::from_bytes::<Value>(&raw) {
            Ok(v) => v,
            Err(_) => return Ok(false),
        }
    };
    let Value::Compound(map) = &mut root else {
        return Ok(false);
    };
    let servers = map.entry("servers".to_string()).or_insert_with(|| Value::List(Vec::new()));
    if !matches!(servers, Value::List(_)) {
        *servers = Value::List(Vec::new());
    }
    let Value::List(list) = servers else {
        return Ok(false);
    };
    let mut changed = false;
    let mut known = false;
    for s in list.iter_mut() {
        let Value::Compound(c) = s else { continue };
        if !matches!(c.get("ip"), Some(Value::String(x)) if same_server(x, ip)) {
            continue;
        }
        known = true;
        if c.remove("hidden").is_some_and(|h| !matches!(h, Value::Byte(0))) {
            changed = true;
        }
    }
    if !known {
        list.insert(0, entry(name, ip));
        changed = true;
    }
    if !changed {
        return Ok(false);
    }
    let bytes = fastnbt::to_bytes(&root).map_err(|e| e.to_string())?;
    std::fs::create_dir_all(game_dir).map_err(|e| e.to_string())?;
    if !raw.is_empty() {
        let _ = std::fs::write(game_dir.join("servers.dat_old"), &raw);
    }
    let tmp = game_dir.join("servers.dat.tmp");
    std::fs::write(&tmp, bytes).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, &path).map_err(|e| e.to_string())?;
    Ok(true)
}

pub fn forget(game_dir: &Path, gone: impl Fn(&str, &str) -> bool) -> Result<usize, String> {
    let path = game_dir.join("servers.dat");
    let Ok(raw) = std::fs::read(&path) else { return Ok(0) };
    let Ok(mut root) = fastnbt::from_bytes::<Value>(&raw) else { return Ok(0) };
    let Value::Compound(map) = &mut root else { return Ok(0) };
    let Some(Value::List(list)) = map.get_mut("servers") else { return Ok(0) };
    let before = list.len();
    list.retain(|s| match s {
        Value::Compound(c) => match (c.get("name"), c.get("ip")) {
            (Some(Value::String(name)), Some(Value::String(ip))) => !gone(name, ip),
            _ => true,
        },
        _ => true,
    });
    let removed = before - list.len();
    if removed > 0 {
        let bytes = fastnbt::to_bytes(&root).map_err(|e| e.to_string())?;
        let tmp = game_dir.join("servers.dat.tmp");
        std::fs::write(&tmp, bytes).map_err(|e| e.to_string())?;
        std::fs::rename(&tmp, &path).map_err(|e| e.to_string())?;
    }
    Ok(removed)
}

pub fn icons(game_dir: &Path) -> Vec<(String, Option<String>)> {
    let Ok(raw) = std::fs::read(game_dir.join("servers.dat")) else { return Vec::new() };
    let Ok(Value::Compound(map)) = fastnbt::from_bytes::<Value>(&raw) else { return Vec::new() };
    let Some(Value::List(list)) = map.get("servers") else { return Vec::new() };
    list.iter()
        .filter_map(|s| {
            let Value::Compound(c) = s else { return None };
            let Some(Value::String(ip)) = c.get("ip") else { return None };
            let icon = match c.get("icon") {
                Some(Value::String(i)) if !i.is_empty() && i.len() < 64 * 1024 => Some(i.clone()),
                _ => None,
            };
            Some((ip.clone(), icon))
        })
        .collect()
}

fn address(server: &Value) -> Option<&str> {
    let Value::Compound(c) = server else { return None };
    match c.get("ip") {
        Some(Value::String(ip)) if !ip.trim().is_empty() => Some(ip),
        _ => None,
    }
}

fn list_of(game_dir: &Path) -> Result<Vec<Value>, String> {
    let Ok(raw) = std::fs::read(game_dir.join("servers.dat")) else { return Ok(Vec::new()) };
    match fastnbt::from_bytes::<Value>(&raw).map_err(|e| e.to_string())? {
        Value::Compound(mut map) => match map.remove("servers") {
            Some(Value::List(list)) => Ok(list),
            _ => Ok(Vec::new()),
        },
        _ => Err("servers.dat не похож на список серверов".into()),
    }
}

pub fn addresses(game_dir: &Path) -> Vec<String> {
    list_of(game_dir).unwrap_or_default().iter().filter_map(address).map(str::to_string).collect()
}

pub fn arrange(game_dir: &Path, wanted: &[String], lender: &Path) -> Result<(), String> {
    let mine = list_of(game_dir)?;
    let theirs = list_of(lender)?;
    let find = |list: &[Value], ip: &str| list.iter().find(|s| address(s).is_some_and(|a| same_server(a, ip))).cloned();
    let next: Vec<Value> = wanted.iter().filter_map(|ip| find(&mine, ip).or_else(|| find(&theirs, ip))).collect();
    if next == mine {
        return Ok(());
    }
    let bytes = fastnbt::to_bytes(&Value::Compound(HashMap::from([("servers".to_string(), Value::List(next))]))).map_err(|e| e.to_string())?;
    let path = game_dir.join("servers.dat");
    if path.is_file() {
        let _ = std::fs::copy(&path, game_dir.join("servers.dat_old"));
    }
    crate::launcher::whole_file::write(&path, &bytes)
}

pub fn entries(game_dir: &Path) -> Vec<(String, String)> {
    read(game_dir, true)
}

pub fn visible(game_dir: &Path) -> Vec<(String, String)> {
    read(game_dir, false)
}

fn read(game_dir: &Path, with_hidden: bool) -> Vec<(String, String)> {
    let Ok(raw) = std::fs::read(game_dir.join("servers.dat")) else { return Vec::new() };
    let Ok(Value::Compound(map)) = fastnbt::from_bytes::<Value>(&raw) else { return Vec::new() };
    let Some(Value::List(list)) = map.get("servers") else { return Vec::new() };
    list.iter()
        .filter_map(|s| {
            let Value::Compound(c) = s else { return None };
            if !with_hidden && c.get("hidden").is_some_and(|h| !matches!(h, Value::Byte(0))) {
                return None;
            }
            let Some(Value::String(ip)) = c.get("ip") else { return None };
            let name = match c.get("name") {
                Some(Value::String(n)) => n.clone(),
                _ => ip.clone(),
            };
            Some((name, ip.clone()))
        })
        .collect()
}

pub fn missing_in(from: &Path, to: &Path) -> Vec<(String, String)> {
    let known = entries(to);
    entries(from)
        .into_iter()
        .filter(|(_, ip)| !known.iter().any(|(_, k)| same_server(k, ip)))
        .collect()
}

pub fn merge(from: &Path, to: &Path) -> Result<u32, String> {
    let mut added = 0;
    for (name, ip) in missing_in(from, to).into_iter().rev() {
        if remember(to, &name, &ip)? {
            added += 1;
        }
    }
    Ok(added)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn direct_connect_entries_are_not_visible() {
        let dir = std::env::temp_dir().join(format!("blau-servers-hidden-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut hidden = entry("Minecraft Server", "back1.example.org:25571");
        if let Value::Compound(c) = &mut hidden {
            c.insert("hidden".into(), Value::Byte(1));
        }
        let list = Value::List(vec![entry("Мой", "mc.example.org"), hidden]);
        let root = Value::Compound(HashMap::from([("servers".to_string(), list)]));
        std::fs::write(dir.join("servers.dat"), fastnbt::to_bytes(&root).unwrap()).unwrap();
        assert_eq!(entries(&dir).len(), 2);
        assert_eq!(visible(&dir), vec![("Мой".to_string(), "mc.example.org".to_string())]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn creates_and_keeps_existing_servers() {
        let dir = std::env::temp_dir().join(format!("blau-servers-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        assert!(remember(&dir, "First", "a.example.com").unwrap());
        assert!(!remember(&dir, "First again", "A.EXAMPLE.COM").unwrap());
        assert!(!remember(&dir, "Same", "a.example.com:25565").unwrap());
        assert!(!remember(&dir, "Same", "a.example.com.").unwrap());
        assert!(remember(&dir, "Second", "b.example.com:25570").unwrap());
        assert!(!remember(&dir, "Second", "B.example.com:25570").unwrap());
        assert!(remember(&dir, "Other port", "b.example.com").unwrap());
        let root: Value = fastnbt::from_bytes(&std::fs::read(dir.join("servers.dat")).unwrap()).unwrap();
        let Value::Compound(map) = root else { panic!() };
        let Some(Value::List(list)) = map.get("servers") else { panic!() };
        assert_eq!(list.len(), 3);
        std::fs::write(dir.join("servers.dat"), b"").unwrap();
        assert!(remember(&dir, "Third", "c.example.com").unwrap());
        let mut hidden = HashMap::new();
        hidden.insert("name".to_string(), Value::String("Quick".into()));
        hidden.insert("ip".to_string(), Value::String("q.example.com".into()));
        hidden.insert("hidden".to_string(), Value::Byte(1));
        let mut root = HashMap::new();
        root.insert("servers".to_string(), Value::List(vec![Value::Compound(hidden)]));
        std::fs::write(dir.join("servers.dat"), fastnbt::to_bytes(&Value::Compound(root)).unwrap()).unwrap();
        assert!(remember(&dir, "Quick", "q.example.com").unwrap());
        let root: Value = fastnbt::from_bytes(&std::fs::read(dir.join("servers.dat")).unwrap()).unwrap();
        let Value::Compound(map) = root else { panic!() };
        let Some(Value::List(list)) = map.get("servers") else { panic!() };
        assert_eq!(list.len(), 1);
        let Value::Compound(only) = &list[0] else { panic!() };
        assert!(only.get("hidden").is_none());
        assert!(!remember(&dir, "Quick", "q.example.com").unwrap());
        let raw = std::fs::read(dir.join("servers.dat")).unwrap();
        assert_eq!(&raw[..3], &[0x0a, 0x00, 0x00]);
        assert!(remember(&dir, "Сервер ✨", "ru.example.com").unwrap());
        std::fs::write(dir.join("servers.dat"), b"garbage").unwrap();
        assert!(!remember(&dir, "Fourth", "d.example.com").unwrap());
        assert_eq!(std::fs::read(dir.join("servers.dat")).unwrap(), b"garbage");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
