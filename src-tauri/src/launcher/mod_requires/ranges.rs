use std::cmp::Ordering;

use crate::launcher::mod_dupes::compare_versions;

use super::model::{Flavor, Want};

fn split_version(v: &str) -> (&str, Option<&str>) {
    let v = v.trim().trim_start_matches(['v', 'V']);
    let v = v.split('+').next().unwrap_or(v);
    match v.find('-') {
        Some(i) => (&v[..i], Some(&v[i + 1..])),
        None => (v, None),
    }
}

fn numbers(core: &str) -> Vec<u64> {
    core.split('.').map(|c| c.chars().take_while(|ch| ch.is_ascii_digit()).collect::<String>().parse().unwrap_or(0)).collect()
}

pub(crate) fn cmp_version(a: &str, b: &str) -> Ordering {
    let (ac, ap) = split_version(a);
    let (bc, bp) = split_version(b);
    let an = numbers(ac);
    let bn = numbers(bc);
    for i in 0..an.len().max(bn.len()) {
        let o = an.get(i).copied().unwrap_or(0).cmp(&bn.get(i).copied().unwrap_or(0));
        if o != Ordering::Equal {
            return o;
        }
    }
    match (ap, bp) {
        (None, None) => Ordering::Equal,
        (None, Some(_)) => Ordering::Greater,
        (Some(_), None) => Ordering::Less,
        (Some(x), Some(y)) => compare_versions(x, y),
    }
}

fn wildcard_match(version: &str, pattern: &str) -> bool {
    let (core, _) = split_version(version);
    let have: Vec<&str> = core.split('.').collect();
    for (i, part) in pattern.split('.').enumerate() {
        if matches!(part, "x" | "X" | "*") {
            return true;
        }
        if have.get(i).map(|h| numbers(h) != numbers(part)).unwrap_or(true) {
            return false;
        }
    }
    true
}

fn bump(v: &str, at: usize) -> String {
    let (core, _) = split_version(v);
    let mut n = numbers(core);
    while n.len() <= at {
        n.push(0);
    }
    n[at] += 1;
    for x in n.iter_mut().skip(at + 1) {
        *x = 0;
    }
    n.iter().map(u64::to_string).collect::<Vec<_>>().join(".")
}

fn semver_one(version: &str, pred: &str) -> bool {
    let p = pred.trim();
    if p.is_empty() || p == "*" {
        return true;
    }
    for (op, f) in [
        (">=", (|o: Ordering| o != Ordering::Less) as fn(Ordering) -> bool),
        ("<=", |o: Ordering| o != Ordering::Greater),
        (">", |o: Ordering| o == Ordering::Greater),
        ("<", |o: Ordering| o == Ordering::Less),
        ("=", |o: Ordering| o == Ordering::Equal),
    ] {
        if let Some(rest) = p.strip_prefix(op) {
            return f(cmp_version(version, rest.trim()));
        }
    }
    if let Some(rest) = p.strip_prefix('~') {
        let n = numbers(split_version(rest).0).len();
        let upper = bump(rest, if n >= 2 { 1 } else { 0 });
        return cmp_version(version, rest) != Ordering::Less && cmp_version(version, &upper) == Ordering::Less;
    }
    if let Some(rest) = p.strip_prefix('^') {
        let upper = bump(rest, 0);
        return cmp_version(version, rest) != Ordering::Less && cmp_version(version, &upper) == Ordering::Less;
    }
    if p.contains(['x', 'X', '*']) {
        return wildcard_match(version, p);
    }
    cmp_version(version, p) == Ordering::Equal
}

pub(super) fn semver_ok(version: &str, range: &str) -> bool {
    range.split_whitespace().all(|pred| semver_one(version, pred)) || range.trim().is_empty()
}

pub(super) fn maven_ok(version: &str, range: &str) -> bool {
    let r = range.trim();
    if r.is_empty() || r == "*" {
        return true;
    }
    if !r.starts_with(['[', '(']) {
        return true;
    }
    let mut rest = r;
    while let Some(open) = rest.find(['[', '(']) {
        let Some(close) = rest[open..].find([']', ')']).map(|c| open + c) else {
            break;
        };
        let body = &rest[open + 1..close];
        let lo_inc = rest[open..].starts_with('[');
        let hi_inc = rest[close..].starts_with(']');
        let ok = if let Some((lo, hi)) = body.split_once(',') {
            let lo = lo.trim();
            let hi = hi.trim();
            let lo_ok = lo.is_empty() || {
                let o = cmp_version(version, lo);
                o == Ordering::Greater || (lo_inc && o == Ordering::Equal)
            };
            let hi_ok = hi.is_empty() || {
                let o = cmp_version(version, hi);
                o == Ordering::Less || (hi_inc && o == Ordering::Equal)
            };
            lo_ok && hi_ok
        } else {
            cmp_version(version, body.trim()) == Ordering::Equal
        };
        if ok {
            return true;
        }
        rest = &rest[close + 1..];
    }
    false
}

pub(super) fn want_ok(w: &Want, version: &str) -> bool {
    match w.flavor {
        Flavor::Semver => w.any_of.iter().any(|r| semver_ok(version, r)),
        Flavor::Maven => w.any_of.iter().any(|r| maven_ok(version, r)),
    }
}

pub(super) fn is_any(w: &Want) -> bool {
    w.any_of.iter().any(|r| {
        let r = r.trim();
        r.is_empty() || r == "*" || (w.flavor == Flavor::Maven && !r.starts_with(['[', '(']))
    })
}

pub(super) fn minimum(range: &str, maven: bool) -> Option<String> {
    let r = range.trim();
    if maven {
        let body = r.strip_prefix('[').or_else(|| r.strip_prefix('('))?;
        let lo = body.split(',').next()?.trim();
        return (!lo.is_empty() && body.contains(',')).then(|| lo.to_string());
    }
    let first = r.split_whitespace().next()?;
    first
        .strip_prefix(">=")
        .or_else(|| first.strip_prefix('^'))
        .or_else(|| first.strip_prefix('~'))
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
}
