use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use tauri::AppHandle;

use crate::launcher::account_store;
use crate::launcher::console_bus;
use crate::launcher::home::HomePersist;
use crate::launcher::instance_prefs::{InstanceOverrides, InstancePrefsStore, JoinTarget};
use crate::launcher::launch_tweaks::{self, LaunchTweaks};
use crate::launcher::launcher_log;
use crate::launcher::retreat::Retreat;

pub struct InstanceLaunch {
    pub row_id: String,
    pub overrides: InstanceOverrides,
}

pub struct GameHooks {
    pub while_gaming: Retreat,
    pub focus_game: bool,
    pub quit_when_game_closed: bool,
    pub count_time: bool,
    pub post_exit: Option<ShellCommand>,
}

#[derive(Clone)]
pub struct ShellCommand {
    pub what: &'static str,
    pub line: String,
    pub env: Vec<(String, String)>,
    pub cwd: PathBuf,
}

impl InstanceLaunch {
    pub fn load(row_id: &str) -> Self {
        Self { row_id: row_id.to_string(), overrides: InstancePrefsStore::get(row_id).overrides }
    }

    pub fn apply_home(&self, home: &mut HomePersist, nick: &mut String) {
        let o = &self.overrides;
        if let Some(j) = &o.java {
            home.memory_mb = j.memory_mb;
        }
        if let Some(w) = &o.window {
            home.while_gaming = w.while_gaming(home.while_gaming);
            home.quit_when_game_closed = w.quit_when_game_closed;
        }
        let account = if home.instance_accounts {
            o.account.as_deref()
        } else {
            if o.account.is_some() {
                launcher_log::append_line(&format!(
                    "Сборка {}: у неё своя учётка, но в настройках велено входить выбранной в лаунчере",
                    self.row_id
                ));
            }
            None
        };
        match account {
            Some(r) if r.starts_with("ms:") => {
                let uuid = &r[3..];
                if account_store::get(uuid).is_some() {
                    home.selected_account = Some(uuid.to_string());
                } else {
                    launcher_log::append_line(&format!(
                        "Сборка {}: её учётки больше нет — вхожу текущей",
                        self.row_id
                    ));
                }
            }
            Some(r) if r.starts_with("nick:") && option_env!("BLAU_NO_OFFLINE").is_none() => {
                let n = r[5..].trim();
                if !n.is_empty() {
                    home.selected_account = None;
                    *nick = n.to_string();
                }
            }
            _ => {}
        }
        if !o.is_empty() {
            launcher_log::append_line(&format!("Сборка {}: свои настройки — {}", self.row_id, self.summary()));
        }
    }

    fn summary(&self) -> String {
        let o = &self.overrides;
        let mut parts = Vec::new();
        if o.window.is_some() {
            parts.push("окно");
        }
        if o.java.is_some() {
            parts.push("Java и память");
        }
        if o.args.is_some() {
            parts.push("параметры");
        }
        if o.account.is_some() {
            parts.push("учётка");
        }
        if o.join.is_some() {
            parts.push("автоподключение");
        }
        if o.play_time_off {
            parts.push("время не считаю");
        }
        if o.commands.is_some() {
            parts.push("свои команды");
        }
        if o.env.is_some() {
            parts.push("переменные окружения");
        }
        if o.natives.is_some() {
            parts.push("свои библиотеки");
        }
        parts.join(", ")
    }

    pub fn tweaks(&self, mut t: LaunchTweaks) -> LaunchTweaks {
        let o = &self.overrides;
        if let Some(w) = &o.window {
            t.fullscreen = w.fullscreen;
            t.width = w.width;
            t.height = w.height;
        }
        if let Some(j) = &o.java {
            t.gc = j.gc.clone();
            t.prealloc = j.prealloc;
            t.utf8 = j.utf8;
        }
        if let Some(a) = &o.args {
            t.custom_enabled = a.custom_enabled;
            t.jvm_args = a.jvm_args.clone();
            t.game_args = a.game_args.clone();
        }
        t
    }

    pub fn natives_jvm(&self) -> Vec<String> {
        let Some(n) = &self.overrides.natives else {
            return Vec::new();
        };
        [("glfw", &n.glfw, "glfw"), ("openal", &n.openal, "openal"), ("sdl", &n.sdl, "SDL3")]
            .into_iter()
            .filter_map(|(lib, path, fallback)| {
                let p = path.as_deref()?.trim();
                let value = if p.is_empty() { fallback } else { p };
                Some(format!("-Dorg.lwjgl.{lib}.libname={value}"))
            })
            .collect()
    }

    pub fn join_server<'a>(&'a self, explicit: Option<&'a str>) -> Option<&'a str> {
        explicit.or(match &self.overrides.join {
            Some(JoinTarget::Server(s)) => Some(s.as_str()),
            _ => None,
        })
    }

    pub fn join_world(&self, explicit_server: bool) -> Option<&str> {
        match &self.overrides.join {
            Some(JoinTarget::World(w)) if !explicit_server && !w.trim().is_empty() => Some(w.trim()),
            _ => None,
        }
    }

    pub fn env(&self) -> Vec<(String, String)> {
        self.overrides
            .env
            .iter()
            .flatten()
            .map(|e| (e.name.trim().to_string(), e.value.clone()))
            .filter(|(k, _)| !k.is_empty())
            .collect()
    }

    pub fn inst_vars(&self, name: &str, inst_dir: &Path, mc_dir: &Path, java: &Path, java_args: &[String]) -> Vec<(String, String)> {
        let mut vars = vec![
            ("INST_NAME".to_string(), name.to_string()),
            ("INST_ID".to_string(), self.row_id.clone()),
            ("INST_DIR".to_string(), inst_dir.display().to_string()),
            ("INST_MC_DIR".to_string(), mc_dir.display().to_string()),
            ("INST_JAVA".to_string(), java.display().to_string()),
            ("INST_JAVA_ARGS".to_string(), java_args.join(" ")),
        ];
        vars.extend(self.env());
        vars
    }

    fn command(&self, what: &'static str, pick: impl Fn(&crate::launcher::instance_prefs::CommandsOverride) -> &String, env: &[(String, String)], cwd: &Path) -> Option<ShellCommand> {
        let line = pick(self.overrides.commands.as_ref()?).trim().to_string();
        (!line.is_empty()).then(|| ShellCommand { what, line, env: env.to_vec(), cwd: cwd.to_path_buf() })
    }

    pub fn pre_launch(&self, env: &[(String, String)], cwd: &Path) -> Option<ShellCommand> {
        self.command("перед запуском", |c| &c.pre_launch, env, cwd)
    }

    pub fn post_exit(&self, env: &[(String, String)], cwd: &Path) -> Option<ShellCommand> {
        self.command("после закрытия", |c| &c.post_exit, env, cwd)
    }

    pub fn wrapper(&self, env: &[(String, String)]) -> Vec<String> {
        let Some(c) = &self.overrides.commands else {
            return Vec::new();
        };
        launch_tweaks::tokenize(&substitute(c.wrapper.trim(), env))
    }

    pub fn hooks(&self, home: &HomePersist, post_exit: Option<ShellCommand>) -> GameHooks {
        GameHooks {
            while_gaming: home.while_gaming,
            focus_game: home.focus_game,
            quit_when_game_closed: home.quit_when_game_closed,
            count_time: !self.overrides.play_time_off,
            post_exit,
        }
    }
}

pub fn substitute(line: &str, env: &[(String, String)]) -> String {
    let mut keys: Vec<&(String, String)> = env.iter().filter(|(k, _)| k.starts_with("INST_")).collect();
    keys.sort_by_key(|(k, _)| std::cmp::Reverse(k.len()));
    let mut out = line.to_string();
    for (k, v) in keys {
        out = out.replace(&format!("${{{k}}}"), v).replace(&format!("${k}"), v);
    }
    out
}

impl ShellCommand {
    pub fn run(&self, app: Option<&AppHandle>) -> Result<(), String> {
        let line = substitute(&self.line, &self.env);
        launcher_log::append_line(&format!("Своя команда {}: {line}", self.what));
        let mut cmd = if cfg!(windows) {
            let mut c = Command::new("cmd");
            c.arg("/C").arg(&line);
            c
        } else {
            let mut c = Command::new("sh");
            c.arg("-c").arg(&line);
            c
        };
        cmd.current_dir(&self.cwd)
            .envs(self.env.iter().cloned())
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            cmd.creation_flags(CREATE_NO_WINDOW);
        }
        let mut child = cmd.spawn().map_err(|e| format!("Своя команда {} не запустилась: {e}", self.what))?;
        let err = child.stderr.take();
        let what = self.what;
        let err_app = app.cloned();
        let err_thread = std::thread::spawn(move || {
            let mut last = String::new();
            for l in err.map(BufReader::new).into_iter().flat_map(|r| r.lines().map_while(Result::ok)) {
                if let Some(a) = &err_app {
                    console_bus::push(a, format!("[команда {what}] {l}"));
                }
                if !l.trim().is_empty() {
                    last = l;
                }
            }
            last
        });
        if let Some(out) = child.stdout.take() {
            for l in BufReader::new(out).lines().map_while(Result::ok) {
                if let Some(a) = app {
                    console_bus::push(a, format!("[команда {}] {l}", self.what));
                }
            }
        }
        let status = child.wait().map_err(|e| e.to_string())?;
        let last = err_thread.join().unwrap_or_default();
        if status.success() {
            launcher_log::append_line(&format!("Своя команда {}: выполнена", self.what));
            return Ok(());
        }
        let code = status.code().map(|c| c.to_string()).unwrap_or_else(|| "?".into());
        launcher_log::append_line(&format!("Своя команда {}: завершилась с кодом {code} {last}", self.what));
        Err(if last.is_empty() {
            format!("Своя команда {} завершилась с кодом {code}", self.what)
        } else {
            format!("Своя команда {} завершилась с кодом {code}: {last}", self.what)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::launcher::instance_prefs::{ArgsOverride, NativesOverride, WindowOverride};

    fn launch(o: InstanceOverrides) -> InstanceLaunch {
        InstanceLaunch { row_id: "r".into(), overrides: o }
    }

    #[test]
    fn substitutes_longest_first() {
        let env = vec![("INST_JAVA".to_string(), "j".to_string()), ("INST_JAVA_ARGS".to_string(), "-Xmx1G".to_string())];
        assert_eq!(substitute("$INST_JAVA $INST_JAVA_ARGS ${INST_JAVA}", &env), "j -Xmx1G j");
    }

    #[test]
    fn overrides_only_their_block() {
        let global = LaunchTweaks { utf8: true, jvm_args: "-Dg=1".into(), custom_enabled: true, ..Default::default() };
        let l = launch(InstanceOverrides {
            window: Some(WindowOverride { fullscreen: true, ..Default::default() }),
            ..Default::default()
        });
        let t = l.tweaks(global.clone());
        assert!(t.fullscreen && t.utf8 && t.custom_enabled);
        let l = launch(InstanceOverrides { args: Some(ArgsOverride::default()), ..Default::default() });
        assert!(!l.tweaks(global).custom_enabled);
    }

    #[test]
    fn instance_without_a_choice_follows_the_launcher() {
        let own = |while_gaming, hide_while_gaming| WindowOverride { while_gaming, hide_while_gaming, ..Default::default() };
        assert_eq!(own(None, false).while_gaming(Retreat::Minimize), Retreat::Minimize);
        assert_eq!(own(None, true).while_gaming(Retreat::Stay), Retreat::Tray);
        assert_eq!(own(Some(Retreat::Stay), true).while_gaming(Retreat::Tray), Retreat::Stay);
    }

    #[test]
    fn natives_props() {
        let l = launch(InstanceOverrides {
            natives: Some(NativesOverride { glfw: Some(String::new()), openal: None, sdl: Some("/x/libSDL3.so".into()) }),
            ..Default::default()
        });
        assert_eq!(l.natives_jvm(), vec!["-Dorg.lwjgl.glfw.libname=glfw", "-Dorg.lwjgl.sdl.libname=/x/libSDL3.so"]);
    }
}
