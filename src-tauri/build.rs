use std::path::PathBuf;

fn write_release_notes() {
    let out_dir = PathBuf::from(std::env::var("OUT_DIR").unwrap_or_else(|_| ".".into()));
    let file = PathBuf::from("..").join("release-notes.json");
    println!("cargo:rerun-if-changed={}", file.display());
    println!("cargo:rerun-if-changed=whats-new.json");
    let release = std::env::var("PROFILE").is_ok_and(|p| p == "release");
    let notes = std::fs::read_to_string(&file)
        .ok()
        .or_else(|| release.then(|| std::fs::read_to_string("whats-new.json").ok()).flatten())
        .unwrap_or_default();
    let _ = std::fs::write(out_dir.join("release_notes.json"), notes.trim());
}

fn curseforge_key() -> bool {
    println!("cargo:rerun-if-env-changed=BM_CURSEFORGE_KEY");
    let file = PathBuf::from("secrets").join("curseforge.key");
    println!("cargo:rerun-if-changed={}", file.display());
    let key = std::env::var("BM_CURSEFORGE_KEY")
        .ok()
        .or_else(|| std::fs::read_to_string(&file).ok())
        .map(|k| k.trim().to_string())
        .filter(|k| !k.is_empty());
    if let Some(k) = &key {
        println!("cargo:rustc-env=BM_CURSEFORGE_KEY={k}");
    }
    key.is_some()
}

const CLOUD_KEYS: [&str; 4] = ["BM_GOOGLE_CLIENT_ID", "BM_GOOGLE_CLIENT_SECRET", "BM_DROPBOX_CLIENT_ID", "BM_YANDEX_CLIENT_ID"];

fn cloud_keys() -> bool {
    let home = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")).map(PathBuf::from);
    let file = home.map(|h| h.join(".tauri").join("bm-cloud.env"));
    let mut text = String::new();
    if let Some(f) = &file {
        println!("cargo:rerun-if-changed={}", f.display());
        text = std::fs::read_to_string(f).unwrap_or_default();
    }
    let clean = |v: &str| {
        let v = v.trim().trim_matches(['"', '\'']).trim();
        (!v.is_empty() && !v.contains(char::is_whitespace)).then(|| v.to_string())
    };
    let written = |name: &str| {
        text.trim_start_matches('\u{feff}')
            .lines()
            .filter_map(|l| l.split_once('='))
            .find_map(|(k, v)| if k.trim() == name { clean(v) } else { None })
    };
    let mut whole = true;
    for name in CLOUD_KEYS {
        println!("cargo:rerun-if-env-changed={name}");
        match std::env::var(name).ok().and_then(|v| clean(&v)).or_else(|| written(name)) {
            Some(v) => println!("cargo:rustc-env={name}={v}"),
            None => whole = false,
        }
    }
    whole
}

fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos") {
        let owner = "src/launcher/friends/owner.m";
        println!("cargo:rerun-if-changed={owner}");
        cc::Build::new().file(owner).flag("-fobjc-arc").flag("-fblocks").compile("bm_owner");
        println!("cargo:rustc-link-lib=framework=Foundation");
        println!("cargo:rustc-link-lib=framework=LocalAuthentication");
    }
    write_release_notes();
    let whole = [curseforge_key(), cloud_keys()].iter().all(|ready| *ready);
    if !whole {
        println!("cargo:warning=Собираю без служебных ключей, это нормально: CurseForge и облачные диски будут выключены, остальное работает");
    }
    tauri_build::build()
}
