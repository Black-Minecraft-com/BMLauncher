use std::path::Path;
use std::process::{Command, Stdio};

pub fn open_with(program: &Path, file: &Path) -> Result<(), String> {
    start(command_for(program, file))
}

#[cfg(target_os = "macos")]
pub fn open_with_system(file: &Path) -> Result<(), String> {
    let mut command = Command::new("open");
    command.arg("-t").arg(file);
    start(command)
}

#[cfg(windows)]
pub fn open_with_system(file: &Path) -> Result<(), String> {
    let mut command = Command::new("explorer");
    command.arg(file);
    start(command)
}

#[cfg(all(unix, not(target_os = "macos")))]
pub fn open_with_system(file: &Path) -> Result<(), String> {
    let mut command = Command::new("xdg-open");
    command.arg(file);
    start(command)
}

#[cfg(windows)]
fn command_for(program: &Path, file: &Path) -> Command {
    let mut command = Command::new(program);
    command.arg(file);
    command
}

#[cfg(unix)]
fn command_for(program: &Path, file: &Path) -> Command {
    if super::find::is_bundle(program) {
        let mut command = Command::new("open");
        command.arg("-a").arg(program).arg(file);
        return command;
    }
    let mut command = Command::new(program);
    command.arg(file);
    command
}

fn start(mut command: Command) -> Result<(), String> {
    #[cfg(target_os = "linux")]
    appimage::forget(&mut command);
    let mut child = command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("Редактор не запустился: {e}"))?;
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

#[cfg(target_os = "linux")]
mod appimage {
    use std::process::Command;

    pub fn forget(command: &mut Command) {
        let Ok(root) = std::env::var("APPDIR") else {
            return;
        };
        if root.is_empty() {
            return;
        }
        for (name, value) in std::env::vars_os() {
            let Some(value) = value.to_str().filter(|v| v.contains(&root)) else {
                continue;
            };
            match without(value, &root) {
                Some(rest) => command.env(name, rest),
                None => command.env_remove(name),
            };
        }
    }

    pub fn without(value: &str, root: &str) -> Option<String> {
        let rest: Vec<&str> = value.split(':').filter(|part| !part.is_empty() && !part.starts_with(root)).collect();
        (!rest.is_empty()).then(|| rest.join(":"))
    }

    #[test]
    fn appimage_folders_do_not_leak_into_the_editor() {
        assert_eq!(without("/tmp/.mount_bm/usr/lib:/opt/lib", "/tmp/.mount_bm"), Some("/opt/lib".into()));
        assert_eq!(without("/tmp/.mount_bm/usr/lib:", "/tmp/.mount_bm"), None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_goes_as_one_separate_argument() {
        let file = Path::new("/games/My Build & more/logs/latest.log");
        let command = command_for(Path::new("/apps/My Editor/editor.exe"), file);
        assert_eq!(command.get_program(), "/apps/My Editor/editor.exe");
        assert_eq!(command.get_args().collect::<Vec<_>>(), [file.as_os_str()]);
    }
}
