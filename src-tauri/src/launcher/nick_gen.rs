use rand::seq::SliceRandom;
use rand::{thread_rng, Rng};

const ADJ: &[&str] = &[
    "lunar", "ivory", "cobalt", "amber", "frosty", "nebula", "neon", "dusty", "velvet", "golden",
    "silent", "frozen", "misty", "ember", "retro", "turbo", "glacier", "shadow", "nexus", "arctic",
    "crimson", "silver", "sonic", "jade", "onyx",
];

const NOUN: &[&str] = &[
    "panda", "finch", "moose", "lark", "otter", "thorn", "pulse", "orbit", "blink", "spire",
    "cipher", "relay", "comet", "voxel", "drift", "delta", "flux", "scout", "forge", "ember",
    "quartz", "fable", "frost", "pixel", "lotus",
];

fn capitalize(w: &str) -> String {
    let mut c = w.chars();
    match c.next() {
        None => String::new(),
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
    }
}

fn trim_max(s: &str, lim: usize) -> String {
    if s.len() <= lim {
        s.to_string()
    } else {
        s.chars().take(lim).collect()
    }
}

fn coerce_letters_only(raw: &str) -> String {
    let mut rng = thread_rng();
    let mut sb: Vec<char> = raw
        .chars()
        .filter(|c| c.is_ascii_alphabetic())
        .take(16)
        .collect();
    while sb.len() < 3 {
        sb.push((b'a' + rng.gen_range(0..26)) as char);
        sb.truncate(16);
    }
    trim_max(&sb.into_iter().collect::<String>(), 16)
}

fn pascal_phrase(rng: &mut impl Rng) -> String {
    let adj = ADJ.choose(rng).unwrap();
    let noun = NOUN.choose(rng).unwrap();
    let s = if rng.gen_bool(0.5) {
        capitalize(adj) + &capitalize(noun)
    } else {
        capitalize(noun) + &capitalize(adj)
    };
    trim_max(&s, 16)
}

pub fn generate_offline_nick() -> String {
    let mut rng = thread_rng();
    for _ in 0..120 {
        let raw = pascal_phrase(&mut rng);
        let coerced = coerce_letters_only(&raw);
        if coerced.len() >= 3
            && coerced.len() <= 16
            && coerced
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_')
        {
            return coerced;
        }
    }
    coerce_letters_only(&pascal_phrase(&mut rng))
}
