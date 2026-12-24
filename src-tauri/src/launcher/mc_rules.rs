use serde_json::Value;

pub fn current_mc_os() -> &'static str {
    if cfg!(target_os = "windows") {
        "windows"
    } else if cfg!(target_os = "macos") {
        "osx"
    } else {
        "linux"
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum RuleOutcome {
    Defer,
    Allow,
    Disallow,
}

fn rule_apply(obj: &serde_json::Map<String, Value>) -> RuleOutcome {
    if let Some(os) = obj.get("os").and_then(|o| o.as_object()) {
        let matches_here = os
            .get("name")
            .and_then(|n| n.as_str())
            .map(|n| n == current_mc_os())
            .unwrap_or(false);
        if !matches_here {
            return RuleOutcome::Defer;
        }
    }
    match obj.get("action").and_then(|a| a.as_str()) {
        Some("allow") => RuleOutcome::Allow,
        Some("disallow") => RuleOutcome::Disallow,
        _ => RuleOutcome::Defer,
    }
}

pub fn rules_allow_chain(rules: Option<&Vec<Value>>) -> bool {
    let rules = match rules {
        Some(r) if !r.is_empty() => r,
        _ => return true,
    };
    let mut acc = RuleOutcome::Disallow;
    for r in rules {
        let obj = match r.as_object() {
            Some(o) => o,
            None => continue,
        };
        let temp = rule_apply(obj);
        if temp != RuleOutcome::Defer {
            acc = temp;
        }
    }
    acc == RuleOutcome::Allow
}

pub fn library_allowed(lib: &serde_json::Map<String, Value>) -> bool {
    rules_allow_chain(lib.get("rules").and_then(|r| r.as_array()))
}
