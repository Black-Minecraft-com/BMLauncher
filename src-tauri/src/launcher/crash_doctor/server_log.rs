use serde::Deserialize;
use serde_json::Value;

#[derive(Deserialize)]
struct ServerSign {
    kind: String,
    all: Vec<String>,
    #[serde(default)]
    who: Vec<String>,
    source: String,
}

#[derive(Deserialize)]
struct ServerCase {
    name: String,
    log: Vec<String>,
    kind: Option<String>,
    who: Option<String>,
}

fn signs() -> Vec<ServerSign> {
    serde_json::from_str(include_str!("knowledge/server_signs.json")).unwrap()
}

fn between(line: &str, ends: &[String]) -> Option<String> {
    let [from, to] = ends else { return None };
    let rest = &line[line.find(from)? + from.len()..];
    Some(rest[..rest.find(to)?].to_string())
}

fn read(log: &[String]) -> Option<(String, Option<String>)> {
    let lines: Vec<&String> = log.iter().filter(|l| !l.contains(": <")).collect();
    let sign = signs().into_iter().find(|s| s.all.iter().all(|a| lines.iter().any(|l| l.contains(a))))?;
    let who = lines.iter().find_map(|l| between(l, &sign.who));
    Some((sign.kind, who))
}

#[test]
fn every_server_case_is_understood() {
    let cases: Vec<ServerCase> = serde_json::from_str(include_str!("lab/server_cases.json")).unwrap();
    let wrong: Vec<String> = cases
        .iter()
        .filter_map(|c| {
            let want = c.kind.clone().map(|k| (k, c.who.clone()));
            let got = read(&c.log);
            (want != got).then(|| format!("{}: ждали {want:?}, вышло {got:?}", c.name))
        })
        .collect();
    println!("серверы: {} из {}", cases.len() - wrong.len(), cases.len());
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn every_server_sign_has_a_source() {
    let known: Value = serde_json::from_str(include_str!("knowledge/sources.json")).unwrap();
    assert!(signs().iter().all(|s| known[&s.source]["url"].is_string()));
}
