use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};

const LONGEST_COMMAND: usize = 32_000;
const LONGEST_WORK_DIR: usize = 258;
const LONGEST_GAMES_ROOT: usize = 140;
const TOO_DEEP: &str = "Папка игры лежит слишком глубоко, Java до неё не достаёт. Перенеси её поближе к началу диска";

fn width(s: &str) -> usize {
    s.encode_utf16().count()
}

fn command_width(argv: &[String]) -> usize {
    argv.iter().map(|a| width(a) + 3).sum()
}

pub(crate) fn root_too_deep(root: &Path) -> bool {
    cfg!(windows) && width(&root.to_string_lossy()) > LONGEST_GAMES_ROOT
}

fn quoted(arg: &str) -> String {
    format!("\"{}\"", arg.replace('\\', "\\\\").replace('"', "\\\""))
}

fn classpath_at(argv: &[String]) -> Option<usize> {
    argv.iter().position(|a| a == "-cp" || a == "-classpath").filter(|at| at + 1 < argv.len())
}

fn reads_arg_files(java: &Path) -> bool {
    java.parent().and_then(Path::parent).is_some_and(|home| home.join("lib").join("modules").is_file())
}

#[cfg(windows)]
fn system_bytes(text: &str) -> Option<Vec<u8>> {
    use windows_sys::Win32::Globalization::{CP_ACP, WC_NO_BEST_FIT_CHARS, WideCharToMultiByte};
    if text.is_ascii() {
        return Some(text.as_bytes().to_vec());
    }
    let wide: Vec<u16> = text.encode_utf16().collect();
    let from = i32::try_from(wide.len()).ok()?;
    let mut out = vec![0u8; wide.len() * 4];
    let room = i32::try_from(out.len()).ok()?;
    let mut lost = 0;
    let used = unsafe { WideCharToMultiByte(CP_ACP, WC_NO_BEST_FIT_CHARS, wide.as_ptr(), from, out.as_mut_ptr(), room, std::ptr::null(), &mut lost) };
    out.truncate(usize::try_from(used).ok().filter(|n| *n > 0)?);
    (lost == 0).then_some(out)
}

#[cfg(not(windows))]
fn system_bytes(text: &str) -> Option<Vec<u8>> {
    Some(text.as_bytes().to_vec())
}

fn file_for(text: &str) -> PathBuf {
    let mut hash = DefaultHasher::new();
    text.hash(&mut hash);
    std::env::temp_dir().join("bm-launcher").join(format!("java-{:016x}.args", hash.finish()))
}

fn pack(argv: &mut Vec<String>, at: usize) -> Option<()> {
    let text = format!("{}\n{}\n", argv[at], quoted(&argv[at + 1]));
    let file = file_for(&text);
    std::fs::create_dir_all(file.parent()?).ok()?;
    std::fs::write(&file, system_bytes(&text)?).ok()?;
    argv.splice(at..at + 2, [format!("@{}", file.to_string_lossy())]);
    Some(())
}

fn squeeze(argv: &mut Vec<String>, java: &Path) -> Result<bool, String> {
    if command_width(argv) <= LONGEST_COMMAND {
        return Ok(false);
    }
    let packed = reads_arg_files(java).then(|| classpath_at(argv)).flatten().and_then(|at| pack(argv, at));
    if packed.is_none() || command_width(argv) > LONGEST_COMMAND {
        return Err(TOO_DEEP.into());
    }
    Ok(true)
}

pub(crate) fn fit(argv: &mut Vec<String>, java: &Path, work_dir: &Path) -> Result<bool, String> {
    if !cfg!(windows) {
        return Ok(false);
    }
    if width(&work_dir.to_string_lossy()) > LONGEST_WORK_DIR {
        return Err(TOO_DEEP.into());
    }
    squeeze(argv, java)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn java(name: &str, modern: bool) -> PathBuf {
        let home = std::env::temp_dir().join(format!("bm-long-{name}-{}", std::process::id()));
        std::fs::create_dir_all(home.join("lib")).unwrap();
        if modern {
            std::fs::write(home.join("lib/modules"), b"x").unwrap();
        }
        home.join("bin").join("java.exe")
    }

    fn command(jars: usize) -> Vec<String> {
        let cp = vec![r"D:\My games\libraries\some\library\library-1.0.jar"; jars].join(";");
        ["java", "-Xmx2G", "-cp", &cp, "Main", "--accessToken", "secret"].map(String::from).to_vec()
    }

    #[test]
    fn short_command_stays_as_it_was() {
        let mut argv = command(10);
        assert!(!squeeze(&mut argv, &java("short", true)).unwrap());
        assert_eq!(argv, command(10));
    }

    #[test]
    fn long_library_list_moves_to_a_file_without_the_token() {
        let mut argv = command(1000);
        assert!(squeeze(&mut argv, &java("long", true)).unwrap());
        assert_eq!(argv.len(), 6);
        assert_eq!(argv[3..], ["Main", "--accessToken", "secret"]);
        let file = argv[2].strip_prefix('@').unwrap();
        let text = std::fs::read_to_string(file).unwrap();
        std::fs::remove_file(file).unwrap();
        assert!(text.starts_with("-cp\n\"D:\\\\My games\\\\libraries"));
        assert!(!text.contains("secret"));
    }

    #[test]
    fn old_java_says_it_in_plain_words() {
        assert_eq!(squeeze(&mut command(1000), &java("old", false)), Err(TOO_DEEP.into()));
    }

    #[cfg(windows)]
    #[test]
    fn deep_folders_are_noticed() {
        let deep = PathBuf::from(format!("D:\\{}", "x".repeat(260)));
        assert_eq!(fit(&mut command(1), &java("deep", true), &deep), Err(TOO_DEEP.into()));
        assert!(root_too_deep(&deep));
        assert!(!root_too_deep(Path::new(r"D:\Games\Minecraft")));
    }
}
