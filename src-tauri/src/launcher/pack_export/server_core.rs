use std::time::Duration;

use serde_json::Value;

use super::loader::GameStack;
use crate::launcher::content;
use crate::launcher::home;
use crate::launcher::paths;

const FABRIC_META: &str = "https://meta.fabricmc.net/v2/versions";
const QUILT_META: &str = "https://meta.quiltmc.org/v3/versions";
const FORGE_MAVEN: &str = "https://maven.minecraftforge.net/";
const NEOFORGE_MAVEN: &str = "https://maven.neoforged.net/releases/";
const MEMORY: &str = "4G";
const JAR_LIMIT: usize = 64 * 1024 * 1024;
const TIMEOUT: Duration = Duration::from_secs(90);
pub const MARKER: &str = ".installed";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Run {
    Jar(String),
    Installed { args_dir: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Recipe {
    pub jar_name: String,
    pub url: String,
    pub install: Option<String>,
    pub run: Run,
}

pub struct ServerCore {
    pub jar_name: String,
    pub jar: Vec<u8>,
    pub start_bat: String,
    pub start_sh: String,
}

fn forge_recipe(mc: &str, v: &str) -> Recipe {
    let id = format!("{mc}-{v}");
    Recipe {
        jar_name: format!("forge-{id}-installer.jar"),
        url: format!("{FORGE_MAVEN}net/minecraftforge/forge/{id}/forge-{id}-installer.jar"),
        install: Some("--installServer".into()),
        run: Run::Installed { args_dir: format!("libraries/net/minecraftforge/forge/{id}") },
    }
}

fn neoforge_recipe(mc: &str, v: &str) -> Recipe {
    let (artifact, ver) = if mc == "1.20.1" { ("forge", format!("1.20.1-{v}")) } else { ("neoforge", v.to_string()) };
    Recipe {
        jar_name: format!("{artifact}-{ver}-installer.jar"),
        url: format!("{NEOFORGE_MAVEN}net/neoforged/{artifact}/{ver}/{artifact}-{ver}-installer.jar"),
        install: Some("--installServer".into()),
        run: Run::Installed { args_dir: format!("libraries/net/neoforged/{artifact}/{ver}") },
    }
}

fn fabric_recipe(mc: &str, v: &str, installer: &str) -> Recipe {
    Recipe {
        jar_name: "fabric-server.jar".into(),
        url: format!("{FABRIC_META}/loader/{mc}/{v}/{installer}/server/jar"),
        install: None,
        run: Run::Jar("fabric-server.jar".into()),
    }
}

fn quilt_recipe(mc: &str, v: &str, installer_url: &str) -> Recipe {
    Recipe {
        jar_name: "quilt-installer.jar".into(),
        url: installer_url.to_string(),
        install: Some(format!("install server {mc} {v} --download-server --install-dir=.")),
        run: Run::Jar("quilt-server-launch.jar".into()),
    }
}

pub fn pick_fabric_installer(list: &Value) -> Option<String> {
    let arr = list.as_array()?;
    let stable = arr.iter().find(|i| i["stable"].as_bool() == Some(true));
    stable.or(arr.first())?["version"].as_str().map(str::to_string)
}

pub fn pick_quilt_installer(list: &Value) -> Option<String> {
    list.as_array()?.first()?["url"].as_str().filter(|u| u.starts_with("https://")).map(str::to_string)
}

async fn get_json(client: &reqwest::Client, url: &str) -> Result<Value, String> {
    client.get(url).send().await.map_err(|e| e.to_string())?.error_for_status().map_err(|e| e.to_string())?.json().await.map_err(|e| e.to_string())
}

async fn recipe(client: &reqwest::Client, stack: &GameStack) -> Result<Recipe, String> {
    let loader = stack.loader.as_deref().ok_or("в сборке нет загрузчика")?;
    let v = stack.loader_version.as_deref().ok_or("не нашёл версию загрузчика")?;
    let mc = stack.minecraft.as_str();
    match loader {
        "forge" => Ok(forge_recipe(mc, v)),
        "neoforge" => Ok(neoforge_recipe(mc, v)),
        "fabric" => {
            let list = get_json(client, &format!("{FABRIC_META}/installer")).await?;
            let installer = pick_fabric_installer(&list).ok_or("Fabric не отдал версию установщика")?;
            Ok(fabric_recipe(mc, v, &installer))
        }
        "quilt" => {
            let list = get_json(client, &format!("{QUILT_META}/installer")).await?;
            let url = pick_quilt_installer(&list).ok_or("Quilt не отдал установщик")?;
            Ok(quilt_recipe(mc, v, &url))
        }
        other => Err(format!("ядро для {other} не умею")),
    }
}

async fn download(client: &reqwest::Client, url: &str) -> Result<Vec<u8>, String> {
    let bytes = crate::launcher::haul::plain(client, url).await?;
    if bytes.is_empty() || bytes.len() > JAR_LIMIT {
        return Err(format!("странный размер файла: {} байт", bytes.len()));
    }
    if !bytes.starts_with(b"PK") {
        return Err("скачался не jar".into());
    }
    Ok(bytes)
}

pub async fn fetch(stack: &GameStack) -> Result<ServerCore, String> {
    let client = content::http()?;
    let work = async {
        let recipe = recipe(&client, stack).await?;
        let jar = download(&client, &recipe.url).await?;
        Ok::<_, String>(ServerCore {
            jar_name: recipe.jar_name.clone(),
            jar,
            start_bat: start_bat(&recipe),
            start_sh: start_sh(&recipe),
        })
    };
    tokio::time::timeout(TIMEOUT, work).await.map_err(|_| "сервер загрузчика не ответил вовремя".to_string())?
}

pub fn java_major(minecraft: &str) -> u32 {
    let from_json = || {
        let h = home::load_home().ok()?;
        let path = paths::version_json_path(minecraft, h.minecraft_directory.as_deref()).ok()?;
        let json: Value = serde_json::from_str(&std::fs::read_to_string(path).ok()?).ok()?;
        java_major_in(&json)
    };
    from_json().unwrap_or(8)
}

pub fn java_major_in(json: &Value) -> Option<u32> {
    json["javaVersion"]["majorVersion"].as_u64().map(|v| v as u32)
}

pub fn start_sh(r: &Recipe) -> String {
    let mut s = String::new();
    s.push_str("#!/bin/sh\n");
    s.push_str("# How much memory the server gets. Change it if needed.\n");
    s.push_str(&format!("MEMORY={MEMORY}\n"));
    s.push_str("cd \"$(dirname \"$0\")\" || exit 1\n\n");
    if let Some(args) = &r.install {
        s.push_str(&format!("if [ ! -f {MARKER} ]; then\n"));
        s.push_str(&format!("  java -jar {} {args} || exit 1\n", r.jar_name));
        s.push_str(&format!("  touch {MARKER}\nfi\n\n"));
    }
    match &r.run {
        Run::Jar(name) => s.push_str(&format!("exec java -Xmx\"$MEMORY\" -jar {name} nogui \"$@\"\n")),
        Run::Installed { args_dir } => {
            s.push_str(&format!("ARGS={args_dir}/unix_args.txt\n"));
            s.push_str("if [ -f \"$ARGS\" ]; then\n  exec java -Xmx\"$MEMORY\" @\"$ARGS\" nogui \"$@\"\nfi\n");
            s.push_str("for f in forge-*.jar; do\n  case \"$f\" in *installer*) continue ;; esac\n");
            s.push_str("  [ -f \"$f\" ] && exec java -Xmx\"$MEMORY\" -jar \"$f\" nogui \"$@\"\ndone\n");
            s.push_str(&format!("echo \"Server files not found. Delete {MARKER} and run this script again.\"\nexit 1\n"));
        }
    }
    s
}

pub fn start_bat(r: &Recipe) -> String {
    let mut lines: Vec<String> = vec![
        "@echo off".into(),
        "rem How much memory the server gets. Change it if needed.".into(),
        format!("set MEMORY={MEMORY}"),
        "cd /d \"%~dp0\"".into(),
        String::new(),
    ];
    if let Some(args) = &r.install {
        lines.push(format!("if not exist {MARKER} ("));
        lines.push(format!("  java -jar \"{}\" {args}", r.jar_name));
        lines.push("  if errorlevel 1 goto fail".into());
        lines.push(format!("  type nul > {MARKER}"));
        lines.push(")".into());
        lines.push(String::new());
    }
    match &r.run {
        Run::Jar(name) => {
            lines.push(format!("java -Xmx%MEMORY% -jar {name} nogui %*"));
            lines.push("goto end".into());
        }
        Run::Installed { args_dir } => {
            lines.push(format!("set ARGS={}\\win_args.txt", args_dir.replace('/', "\\")));
            lines.push("if exist \"%ARGS%\" (".into());
            lines.push("  java -Xmx%MEMORY% @%ARGS% nogui %*".into());
            lines.push("  goto end".into());
            lines.push(")".into());
            lines.push("for %%f in (forge-*.jar) do (".into());
            lines.push("  echo %%f | findstr /i installer >nul || (".into());
            lines.push("    java -Xmx%MEMORY% -jar \"%%f\" nogui %*".into());
            lines.push("    goto end".into());
            lines.push("  )".into());
            lines.push(")".into());
            lines.push(format!("echo Server files not found. Delete {MARKER} and run this script again."));
        }
    }
    lines.extend([String::new(), ":fail".into(), "pause".into(), "exit /b 1".into(), String::new(), ":end".into(), "pause".into()]);
    let mut out = lines.join("\r\n");
    out.push_str("\r\n");
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn builds_loader_urls() {
        let f = forge_recipe("1.20.1", "47.2.0");
        assert_eq!(f.url, "https://maven.minecraftforge.net/net/minecraftforge/forge/1.20.1-47.2.0/forge-1.20.1-47.2.0-installer.jar");
        assert_eq!(f.run, Run::Installed { args_dir: "libraries/net/minecraftforge/forge/1.20.1-47.2.0".into() });

        let n = neoforge_recipe("1.21.1", "21.1.77");
        assert_eq!(n.url, "https://maven.neoforged.net/releases/net/neoforged/neoforge/21.1.77/neoforge-21.1.77-installer.jar");
        assert_eq!(n.jar_name, "neoforge-21.1.77-installer.jar");

        let old = neoforge_recipe("1.20.1", "47.1.106");
        assert_eq!(old.url, "https://maven.neoforged.net/releases/net/neoforged/forge/1.20.1-47.1.106/forge-1.20.1-47.1.106-installer.jar");
        assert_eq!(old.run, Run::Installed { args_dir: "libraries/net/neoforged/forge/1.20.1-47.1.106".into() });

        let fab = fabric_recipe("1.20.1", "0.16.10", "1.1.2");
        assert_eq!(fab.url, "https://meta.fabricmc.net/v2/versions/loader/1.20.1/0.16.10/1.1.2/server/jar");
        assert_eq!(fab.install, None);

        let q = quilt_recipe("1.20.1", "0.26.0", "https://x/quilt-installer.jar");
        assert_eq!(q.install.as_deref(), Some("install server 1.20.1 0.26.0 --download-server --install-dir=."));
        assert_eq!(q.run, Run::Jar("quilt-server-launch.jar".into()));
    }

    #[test]
    fn picks_installers() {
        let fabric = json!([{ "version": "1.2.0-beta", "stable": false }, { "version": "1.1.2", "stable": true }]);
        assert_eq!(pick_fabric_installer(&fabric).as_deref(), Some("1.1.2"));
        let quilt = json!([{ "url": "https://maven.quiltmc.org/q-0.15.1.jar" }]);
        assert_eq!(pick_quilt_installer(&quilt).as_deref(), Some("https://maven.quiltmc.org/q-0.15.1.jar"));
        assert_eq!(pick_quilt_installer(&json!([{ "url": "http://bad" }])), None);
        assert_eq!(pick_fabric_installer(&json!([])), None);
    }

    #[test]
    fn reads_java_major() {
        assert_eq!(java_major_in(&json!({ "javaVersion": { "majorVersion": 21 } })), Some(21));
        assert_eq!(java_major_in(&json!({})), None);
    }

    #[test]
    fn writes_scripts() {
        let fab = fabric_recipe("1.20.1", "0.16.10", "1.1.2");
        let sh = start_sh(&fab);
        assert!(sh.starts_with("#!/bin/sh\n"));
        assert!(!sh.contains('\r'));
        assert!(!sh.contains(MARKER));
        assert!(sh.contains("exec java -Xmx\"$MEMORY\" -jar fabric-server.jar nogui"));
        let bat = start_bat(&fab);
        assert!(bat.lines().all(|l| !l.contains('\n')));
        assert!(bat.contains("java -Xmx%MEMORY% -jar fabric-server.jar nogui %*\r\n"));
        assert!(bat.ends_with("pause\r\n"));

        let forge = forge_recipe("1.20.1", "47.2.0");
        let sh = start_sh(&forge);
        assert!(sh.contains("java -jar forge-1.20.1-47.2.0-installer.jar --installServer || exit 1"));
        assert!(sh.contains("ARGS=libraries/net/minecraftforge/forge/1.20.1-47.2.0/unix_args.txt"));
        let bat = start_bat(&forge);
        assert!(bat.contains("set ARGS=libraries\\net\\minecraftforge\\forge\\1.20.1-47.2.0\\win_args.txt"));
        assert!(bat.contains("if not exist .installed ("));
        assert_eq!(bat.matches("\r\n").count(), bat.matches('\n').count());
    }
}
