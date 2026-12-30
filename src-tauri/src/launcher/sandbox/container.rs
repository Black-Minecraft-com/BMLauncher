use std::ffi::{c_void, OsStr};
use std::io::{PipeReader, Read};
use std::os::windows::ffi::OsStrExt;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::ptr::{null, null_mut};

use windows_sys::Win32::Foundation::{SetHandleInformation, HANDLE_FLAG_INHERIT, INVALID_HANDLE_VALUE, LocalFree, WAIT_OBJECT_0};
use windows_sys::Win32::Security::Authorization::{ConvertSidToStringSidW, ConvertStringSidToSidW};
use windows_sys::Win32::Security::Isolation::{CreateAppContainerProfile, DeriveAppContainerSidFromAppContainerName};
use windows_sys::Win32::Security::{DeriveCapabilitySidsFromName, FreeSid, PSID, SECURITY_CAPABILITIES, SID_AND_ATTRIBUTES};
use windows_sys::Win32::System::Threading::{
    CreateProcessW, DeleteProcThreadAttributeList, GetExitCodeProcess, InitializeProcThreadAttributeList, UpdateProcThreadAttribute, WaitForSingleObject, CREATE_NO_WINDOW, CREATE_UNICODE_ENVIRONMENT,
    EXTENDED_STARTUPINFO_PRESENT, INFINITE, PROCESS_INFORMATION, PROC_THREAD_ATTRIBUTE_HANDLE_LIST, PROC_THREAD_ATTRIBUTE_SECURITY_CAPABILITIES, STARTF_USESTDHANDLES, STARTUPINFOEXW,
};

use super::{files_named_in, inside, libraries_of};
use crate::launcher::{launcher_log, whole_file};

const SHARED: &str = "bmLauncherShared";
const SCRATCH: [&str; 3] = ["-Djna.tmpdir=", "-Dorg.lwjgl.system.SharedLibraryExtractPath=", "-Dio.netty.native.workdir="];
const HELPER: &[u8] = include_bytes!("../../../sandbox/bm-box.jar");
const NET: [&str; 3] = ["S-1-15-3-1", "S-1-15-3-2", "S-1-15-3-3"];
const ENABLED: u32 = 4;
const READ: &str = "RX";
const WRITE: &str = "M";

pub struct BoxedChild {
    pub pid: u32,
    process: OwnedHandle,
    pub stdout: Option<PipeReader>,
    pub stderr: Option<PipeReader>,
}

struct Sid(PSID);

struct Rights {
    sid: Sid,
    own: String,
}

fn wide(text: impl AsRef<OsStr>) -> Vec<u16> {
    text.as_ref().encode_wide().chain([0]).collect()
}

fn last_error(what: &str) -> String {
    format!("{what}: {}", std::io::Error::last_os_error())
}

impl Drop for Sid {
    fn drop(&mut self) {
        unsafe { FreeSid(self.0) };
    }
}

fn sid_text(sid: PSID) -> Option<String> {
    let mut text = null_mut();
    if unsafe { ConvertSidToStringSidW(sid, &mut text) } == 0 {
        return None;
    }
    unsafe {
        let len = (0..).take_while(|i| *text.add(*i) != 0).count();
        let name = String::from_utf16_lossy(std::slice::from_raw_parts(text, len));
        LocalFree(text.cast());
        Some(name)
    }
}

fn shared() -> Result<String, String> {
    capability(SHARED).first().and_then(|sid| sid_text(sid.0)).ok_or_else(|| last_error("общие файлы игры"))
}

fn icacls(path: &Path, args: &[&str]) -> Result<String, String> {
    let out = Command::new("icacls").arg(path).args(args).creation_flags(CREATE_NO_WINDOW).output().map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(format!("не вышло открыть игре {}", path.display()));
    }
    Ok(String::from_utf8_lossy(&out.stdout).to_string())
}

fn give(who: &str, path: &Path, right: &str) -> Result<(), String> {
    let rule = if path.is_dir() { format!("*{who}:(OI)(CI){right}") } else { format!("*{who}:{right}") };
    icacls(path, &["/grant", &rule, "/q"]).map(|_| ())
}

fn give_once(who: &str, path: &Path, right: &str) -> Result<(), String> {
    if icacls(path, &[]).is_ok_and(|rules| rules.contains(who)) {
        return Ok(());
    }
    give(who, path, right)
}

impl Rights {
    fn open(build: &str) -> Result<Self, String> {
        let name = wide(format!("BMLauncher.{build}"));
        let title = wide("BM Launcher: Minecraft");
        let mut sid: PSID = null_mut();
        let made = unsafe { CreateAppContainerProfile(name.as_ptr(), title.as_ptr(), title.as_ptr(), null(), 0, &mut sid) };
        if made < 0 && unsafe { DeriveAppContainerSidFromAppContainerName(name.as_ptr(), &mut sid) } < 0 {
            return Err(format!("Windows не дал создать отдельное место для игры (код {made:#x})"));
        }
        let own = sid_text(sid).ok_or_else(|| last_error("имя песочницы"))?;
        Ok(Self { sid: Sid(sid), own })
    }
}

pub fn close_door(path: &Path) {
    let closed = shared().and_then(|who| icacls(path, &["/remove:g", &format!("*{who}"), "/t", "/c", "/q"]));
    if let Err(e) = closed {
        launcher_log::append_line(&format!("Песочница: {e}"));
    }
}

fn quote(arg: &str) -> String {
    if !arg.is_empty() && !arg.contains([' ', '\t', '"', '\n']) {
        return arg.to_string();
    }
    let mut out = String::from("\"");
    let mut slashes = 0;
    for c in arg.chars() {
        match c {
            '\\' => slashes += 1,
            '"' => {
                out.push_str(&"\\".repeat(slashes + 1));
                slashes = 0;
            }
            _ => slashes = 0,
        }
        out.push(c);
    }
    out.push_str(&"\\".repeat(slashes));
    out.push('"');
    out
}

fn environment(extra: &[(String, String)], home: &Path, tmp: &Path) -> Vec<u16> {
    let mut all: Vec<(String, String)> = std::env::vars_os().map(|(k, v)| (k.to_string_lossy().to_string(), v.to_string_lossy().to_string())).collect();
    let mut set = |key: &str, value: String| {
        all.retain(|(k, _)| !k.eq_ignore_ascii_case(key));
        all.push((key.to_string(), value));
    };
    for (key, value) in extra {
        set(key, value.clone());
    }
    for key in ["TEMP", "TMP"] {
        set(key, tmp.display().to_string());
    }
    for key in ["APPDATA", "LOCALAPPDATA", "USERPROFILE"] {
        set(key, home.display().to_string());
    }
    all.sort_by_key(|(k, _)| k.to_uppercase());
    let mut block: Vec<u16> = all.iter().flat_map(|(k, v)| wide(format!("{k}={v}"))).collect();
    block.push(0);
    block
}

struct Capability(PSID);

impl Drop for Capability {
    fn drop(&mut self) {
        unsafe { LocalFree(self.0) };
    }
}

fn capability(name: &str) -> Vec<Capability> {
    let name = wide(name);
    let (mut groups, mut groups_n, mut sids, mut sids_n) = (null_mut(), 0u32, null_mut(), 0u32);
    if unsafe { DeriveCapabilitySidsFromName(name.as_ptr(), &mut groups, &mut groups_n, &mut sids, &mut sids_n) } == 0 {
        return Vec::new();
    }
    unsafe {
        let list = (0..sids_n as usize).map(|i| Capability(*sids.add(i))).collect();
        for i in 0..groups_n as usize {
            LocalFree(*groups.add(i));
        }
        LocalFree(groups.cast());
        LocalFree(sids.cast());
        list
    }
}

fn capabilities() -> Vec<Capability> {
    let net = NET.iter().filter_map(|text| {
        let mut sid = null_mut();
        (unsafe { ConvertStringSidToSidW(wide(text).as_ptr(), &mut sid) } != 0).then_some(Capability(sid))
    });
    net.chain(capability("microphone")).chain(capability(SHARED)).collect()
}

fn keep_scratch_inside(argv: &mut [String], tmp: &Path) {
    for arg in argv.iter_mut() {
        if let Some(key) = SCRATCH.iter().find(|key| arg.starts_with(**key)) {
            *arg = format!("{key}{}", tmp.display());
        }
    }
}

fn closet(argv: &[String]) -> Option<PathBuf> {
    let file = argv.iter().find_map(|a| a.strip_prefix("-Dblau.cosmetics.config="))?;
    let folder = Path::new(file).parent()?;
    folder.parent()?.file_name().is_some_and(|n| n == "cosmetics").then(|| folder.to_path_buf())
}

fn let_in(own: &str, argv: &[String], java: &Path, game_dir: &Path, room: &Path, doors: &[(PathBuf, bool)]) -> Result<(), String> {
    let shared = shared()?;
    give(own, game_dir, WRITE)?;
    give_once(own, room, WRITE)?;
    let system: Vec<PathBuf> = ["ProgramFiles", "ProgramFiles(x86)", "SystemRoot"].iter().filter_map(std::env::var_os).map(PathBuf::from).collect();
    let mut open: Vec<PathBuf> = vec![game_dir.to_path_buf(), room.to_path_buf()];
    if let Some(closet) = closet(argv).filter(|c| c.is_dir()) {
        give_once(&shared, &closet, WRITE)?;
        open.push(closet);
    }
    let files = files_named_in(argv);
    let java_home = java.parent().and_then(Path::parent).map(Path::to_path_buf);
    let folders = java_home.into_iter().chain(libraries_of(&files)).chain(files.iter().filter(|f| f.is_dir()).cloned());
    for folder in folders {
        if open.iter().chain(&system).any(|p| inside(&folder, p)) {
            continue;
        }
        give_once(&shared, &folder, READ)?;
        let skins = folder.join("skins");
        if folder.join("objects").is_dir() && std::fs::create_dir_all(&skins).is_ok() {
            give(&shared, &skins, WRITE)?;
        }
        open.push(folder);
    }
    for file in files.iter().filter(|f| f.is_file()) {
        if open.iter().chain(&system).any(|p| inside(file, p)) {
            continue;
        }
        let who = if file.extension().is_some_and(|e| e.eq_ignore_ascii_case("jar")) { &shared } else { own };
        give_once(who, file, READ)?;
    }
    for (door, write) in doors.iter().filter(|(d, _)| d.is_dir()) {
        give_once(&shared, door, if *write { WRITE } else { READ })?;
    }
    Ok(())
}

pub fn start(build: &str, argv: &mut Vec<String>, java: &Path, env: &[(String, String)], game_dir: &Path, base: &Path, doors: &[(PathBuf, bool)]) -> Result<BoxedChild, String> {
    if argv.first().map(Path::new) != Some(java) {
        return Err("у сборки задана своя команда-обёртка, вместе с песочницей она не работает".into());
    }
    let room = base.join(build);
    let (home, tmp) = (room.join("home"), room.join("tmp"));
    for dir in [&home, &tmp] {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let helper = room.join("bm-box.jar");
    if std::fs::read(&helper).map_or(true, |old| old != HELPER) {
        whole_file::write(&helper, HELPER)?;
    }
    let own = [format!("-javaagent:{}", helper.display()), format!("-Djava.io.tmpdir={}", tmp.display()), format!("-Duser.home={}", home.display())];
    keep_scratch_inside(argv, &tmp);
    argv.splice(1..1, own);
    let rights = Rights::open(build)?;
    let_in(&rights.own, argv, java, game_dir, &room, doors)?;
    let block = environment(env, &home, &tmp);
    rehearse(&rights, argv, &block, &helper, game_dir)?;
    run(&rights, argv, &block, game_dir)
}

fn rehearse(rights: &Rights, argv: &[String], block: &[u16], helper: &Path, game_dir: &Path) -> Result<(), String> {
    let mut check: Vec<String> = argv[..4].to_vec();
    check.extend(["-Xmx64M", "-Dfile.encoding=UTF-8", "-Dsun.stderr.encoding=UTF-8", "-Dstderr.encoding=UTF-8", "-cp"].map(String::from));
    check.extend([helper.display().to_string(), "bm.box.Check".into(), game_dir.display().to_string()]);
    let mut child = run(rights, &check, block, game_dir)?;
    let mut said = String::new();
    let stderr = child.stderr.take().map(|mut pipe| {
        let mut raw = Vec::new();
        let _ = pipe.read_to_end(&mut raw);
        raw
    });
    said.push_str(&String::from_utf8_lossy(&stderr.unwrap_or_default()));
    if child.wait() == Some(0) {
        return Ok(());
    }
    launcher_log::append_line(&format!("Песочница: проба сохранения не прошла: {}", said.trim()));
    Err(format!("в ней не получается сохранить файлы, и миры могли бы пострадать ({})", said.lines().next().unwrap_or("Java не ответила").trim()))
}

fn run(rights: &Rights, argv: &[String], block: &[u16], game_dir: &Path) -> Result<BoxedChild, String> {
    let line = argv.iter().map(|a| quote(a)).collect::<Vec<_>>().join(" ");
    if line.encode_utf16().count() >= 32_767 {
        return Err("команда запуска получилась слишком длинной для Windows".into());
    }
    let mut line = wide(line);
    let cwd = wide(game_dir);
    let sids = capabilities();
    let mut caps: Vec<SID_AND_ATTRIBUTES> = sids.iter().map(|sid| SID_AND_ATTRIBUTES { Sid: sid.0, Attributes: ENABLED }).collect();
    let limits = SECURITY_CAPABILITIES { AppContainerSid: rights.sid.0, Capabilities: caps.as_mut_ptr(), CapabilityCount: caps.len() as u32, Reserved: 0 };

    let (out_read, out_write) = std::io::pipe().map_err(|e| e.to_string())?;
    let (err_read, err_write) = std::io::pipe().map_err(|e| e.to_string())?;
    let handles = [out_write.as_raw_handle(), err_write.as_raw_handle()];
    for handle in handles {
        unsafe { SetHandleInformation(handle, HANDLE_FLAG_INHERIT, HANDLE_FLAG_INHERIT) };
    }

    let mut size = 0usize;
    unsafe { InitializeProcThreadAttributeList(null_mut(), 2, 0, &mut size) };
    let mut list = vec![0u64; size.div_ceil(8)];
    let attributes = list.as_mut_ptr().cast::<c_void>();
    let mut info = PROCESS_INFORMATION::default();
    let started = unsafe {
        if InitializeProcThreadAttributeList(attributes, 2, 0, &mut size) == 0 {
            return Err(last_error("подготовка процесса"));
        }
        let put = |kind: u32, value: *const c_void, len: usize| UpdateProcThreadAttribute(attributes, 0, kind as usize, value, len, null_mut(), null());
        let ready = put(PROC_THREAD_ATTRIBUTE_SECURITY_CAPABILITIES, (&raw const limits).cast(), size_of::<SECURITY_CAPABILITIES>()) != 0
            && put(PROC_THREAD_ATTRIBUTE_HANDLE_LIST, handles.as_ptr().cast(), size_of_val(&handles)) != 0;
        let mut start = STARTUPINFOEXW::default();
        start.StartupInfo.cb = size_of::<STARTUPINFOEXW>() as u32;
        start.StartupInfo.dwFlags = STARTF_USESTDHANDLES;
        start.StartupInfo.hStdInput = INVALID_HANDLE_VALUE;
        start.StartupInfo.hStdOutput = handles[0];
        start.StartupInfo.hStdError = handles[1];
        start.lpAttributeList = attributes;
        let flags = CREATE_NO_WINDOW | CREATE_UNICODE_ENVIRONMENT | EXTENDED_STARTUPINFO_PRESENT;
        let ok = ready && CreateProcessW(null(), line.as_mut_ptr(), null(), null(), 1, flags, block.as_ptr().cast(), cwd.as_ptr(), (&raw const start).cast(), &mut info) != 0;
        let failed = (!ok).then(|| last_error("Windows не запустил Java"));
        DeleteProcThreadAttributeList(attributes);
        drop(sids);
        failed
    };
    if let Some(e) = started {
        return Err(e);
    }
    let process = unsafe {
        drop(OwnedHandle::from_raw_handle(info.hThread));
        OwnedHandle::from_raw_handle(info.hProcess)
    };
    Ok(BoxedChild { pid: info.dwProcessId, process, stdout: Some(out_read), stderr: Some(err_read) })
}

impl BoxedChild {
    pub fn wait(&mut self) -> Option<i32> {
        let handle = self.process.as_raw_handle();
        let mut code = 0u32;
        let done = unsafe { WaitForSingleObject(handle, INFINITE) == WAIT_OBJECT_0 && GetExitCodeProcess(handle, &mut code) != 0 };
        done.then_some(code as i32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arguments_survive_the_trip() {
        assert_eq!(quote("-Xmx2G"), "-Xmx2G");
        assert_eq!(quote("C:\\My Games\\"), "\"C:\\My Games\\\\\"");
        assert_eq!(quote("a \"b\""), "\"a \\\"b\\\"\"");
        assert_eq!(quote(""), "\"\"");
    }

    #[test]
    fn unpacked_libraries_never_land_in_the_shared_folder() {
        let mut argv = vec!["-Djna.tmpdir=C:\\natives".to_string(), "-Djava.library.path=C:\\natives".into()];
        keep_scratch_inside(&mut argv, Path::new("D:\\tmp"));
        assert_eq!(argv, ["-Djna.tmpdir=D:\\tmp", "-Djava.library.path=C:\\natives"]);
    }

    #[test]
    fn only_the_wardrobe_of_one_player_is_opened() {
        let of = |path: &str| closet(&[format!("-Dblau.cosmetics.config={path}")]);
        assert_eq!(of("C:\\bm\\cosmetics\\steve\\cosmetics.json"), Some(PathBuf::from("C:\\bm\\cosmetics\\steve")));
        assert_eq!(of("C:\\bm\\cosmetics.json"), None);
    }

    const PROBE: &str = r#"
import java.io.*; import java.net.*; import java.nio.file.*;
public class Probe {
  static void say(String what, Object value) { System.out.println(what + "=" + value); }
  static boolean reads(String path) { File f = new File(path); try { if (f.isDirectory() || !f.isFile()) return f.list() != null; new FileInputStream(f).close(); return true; } catch (IOException e) { return false; } }
  static boolean writes(String dir) { try { File f = new File(dir, "bm-probe-" + System.nanoTime()); new FileOutputStream(f).close(); return f.delete(); } catch (IOException e) { return false; } }
  interface Act { Object run() throws Throwable; }
  static void op(String what, Act act) { try { Object o = act.run(); say("op " + what, o == null ? "ok" : o); } catch (Throwable e) { say("op " + what, "FAIL " + e); } }
  static void files(File dir, String in) {
    final File d = new File(dir, "ops"); d.mkdirs(); final Path p = d.toPath();
    op(in + " File.createTempFile", () -> File.createTempFile("level", ".dat", d).delete() ? null : "FAIL");
    op(in + " Files.createTempFile", () -> { Files.delete(Files.createTempFile(p, "level", ".dat")); return null; });
    op(in + " createDirectories", () -> { Files.createDirectories(p.resolve("a/b/c")); return null; });
    op(in + " write", () -> { Files.write(p.resolve("one"), new byte[9000]); Files.write(p.resolve("two"), new byte[7]); return null; });
    op(in + " replace", () -> { Files.move(p.resolve("two"), p.resolve("one"), StandardCopyOption.REPLACE_EXISTING); return Files.size(p.resolve("one")) == 7 ? null : "FAIL"; });
    op(in + " atomic", () -> { Files.write(p.resolve("two"), new byte[5]); Files.move(p.resolve("two"), p.resolve("one"), StandardCopyOption.ATOMIC_MOVE); return null; });
    op(in + " rename", () -> new File(d, "one").renameTo(new File(d, "three")) ? null : "FAIL");
    op(in + " copy", () -> { Files.copy(p.resolve("three"), p.resolve("four"), StandardCopyOption.COPY_ATTRIBUTES); return null; });
    op(in + " lock", () -> { try (java.nio.channels.FileChannel c = java.nio.channels.FileChannel.open(p.resolve("session.lock"), StandardOpenOption.CREATE, StandardOpenOption.WRITE)) { c.write(java.nio.ByteBuffer.wrap(new byte[3])); c.force(true); return c.tryLock().isValid() ? null : "FAIL"; } });
    op(in + " dsync", () -> { try (java.nio.channels.FileChannel c = java.nio.channels.FileChannel.open(p.resolve("r.mca"), StandardOpenOption.CREATE, StandardOpenOption.READ, StandardOpenOption.WRITE, StandardOpenOption.DSYNC)) { c.write(java.nio.ByteBuffer.wrap(new byte[4096]), 8192); c.map(java.nio.channels.FileChannel.MapMode.READ_WRITE, 0, 4096).force(); return null; } });
    op(in + " times", () -> { Files.setLastModifiedTime(p.resolve("three"), java.nio.file.attribute.FileTime.fromMillis(1000)); return new File(d, "three").setLastModified(5000) ? null : "FAIL"; });
    op(in + " writable", () -> Files.isWritable(p) && new File(d, "three").canWrite() ? null : "FAIL");
    op(in + " canonical", () -> new File(d, "three").getCanonicalPath().endsWith("three") ? null : "FAIL");
    op(in + " realFile", () -> { p.resolve("three").toRealPath(); return null; });
    op(in + " store", () -> Files.getFileStore(p).getUsableSpace() > 0 ? null : "FAIL");
    op(in + " space", () -> d.getUsableSpace() > 0 ? null : "FAIL");
    op(in + " zip", () -> { try (FileSystem z = FileSystems.newFileSystem(URI.create("jar:" + p.resolve("mod.jar").toUri()), java.util.Collections.singletonMap("create", "true"))) { Files.write(z.getPath("/x"), new byte[3]); } return null; });
    op(in + " watch", () -> { try (WatchService w = FileSystems.getDefault().newWatchService()) { p.register(w, StandardWatchEventKinds.ENTRY_MODIFY); } return null; });
    op(in + " clean", () -> { try (java.util.stream.Stream<Path> all = Files.walk(p)) { all.sorted(java.util.Comparator.reverseOrder()).forEach(x -> x.toFile().delete()); } return Files.exists(p) ? "FAIL" : null; });
  }
  public static void main(String[] a) throws Exception {
    say("arg", a[0]);
    say("game", writes("."));
    say("moved", reads("moved/inside.txt"));
    say("real", Paths.get(".").toRealPath().equals(Paths.get(a[1].substring(2))));
    files(new File("."), "game");
    files(new File(System.getProperty("java.io.tmpdir")), "tmp");
    ServerSocket own = null; try { own = new ServerSocket(0); Socket s = new Socket("127.0.0.1", own.getLocalPort()); s.close(); say("loopback", true); } catch (IOException e) { say("loopback", e); }
    try { javax.net.ssl.SSLContext.getDefault(); say("ssl", true); } catch (Throwable e) { say("ssl", e); }
    try { java.lang.management.ManagementFactory.getOperatingSystemMXBean().getSystemLoadAverage(); say("bean", true); } catch (Throwable e) { say("bean", e); }
    try { Process p = new ProcessBuilder(System.getProperty("java.home") + "/bin/java", "-version").start(); say("child", p.waitFor() == 0); } catch (Throwable e) { say("child", e); }
    say("tmp", writes(System.getProperty("java.io.tmpdir")));
    say("home", writes(System.getProperty("user.home")));
    say("secret", reads(a[2].substring(2)));
    say("secretDir", writes(a[3].substring(2)));
    say("profile", reads(a[4].substring(2)));
    say("neighbour", reads(a[6].substring(2)));
    say("doorRead", reads(a[5].substring(2)));
    say("doorWrite", writes(a[5].substring(2)));
    try (Socket s = new Socket()) { s.connect(new InetSocketAddress("1.1.1.1", 443), 6000); say("net", true); } catch (IOException e) { say("net", e); }
    System.err.println("err=ok");
    System.exit(7);
  }
}"#;

    #[test]
    #[ignore]
    fn real_java_lives_inside_and_sees_nothing_else() {
        let base = std::env::temp_dir().canonicalize().unwrap().to_string_lossy().trim_start_matches("\\\\?\\").to_string();
        let base = PathBuf::from(base).join(format!("bm box {}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let (game, neighbour, room, other, door, classes) = (base.join("Моя игра"), base.join("Соседняя"), base.join("room"), base.join("other"), base.join("door"), base.join("libraries"));
        for dir in [&game, &neighbour, &room, &other, &door, &classes, &other.join("moved")] {
            std::fs::create_dir_all(dir).unwrap();
        }
        std::fs::write(other.join("secret.txt"), "пароль").unwrap();
        std::fs::write(other.join("moved/inside.txt"), "x").unwrap();
        std::fs::write(classes.join("Probe.java"), PROBE).unwrap();
        std::fs::rename(other.join("moved"), game.join("moved")).unwrap();
        let javas = std::env::var("BM_JAVAS").expect("BM_JAVAS");
        let homes: Vec<&str> = javas.split(';').collect();
        let compiler = Path::new(homes[0]).join("bin/javac.exe");
        assert!(Command::new(&compiler).args(["-encoding", "UTF-8", "-d"]).arg(&classes).arg(classes.join("Probe.java")).status().unwrap().success());
        let mut runs: Vec<(&str, &str, &PathBuf, &PathBuf)> = vec![(homes[0], "bmtest2", &neighbour, &game)];
        runs.extend(homes.iter().map(|home| (*home, "bmtest1", &game, &neighbour)));
        for (home, build, game, neighbour) in runs {
            if build == "bmtest2" {
                std::fs::create_dir_all(game.join("moved")).unwrap();
                std::fs::write(game.join("moved/inside.txt"), "x").unwrap();
            }
            let java = Path::new(home).join("bin").join("java.exe");
            let veiled = |p: &Path| format!("x|{}", p.display());
            let mut argv = vec![java.display().to_string(), "-cp".into(), classes.display().to_string(), "Probe".into(), "one \"two\" \\".into()];
            argv.extend([veiled(game), veiled(&other.join("secret.txt")), veiled(&other), veiled(&dirs::home_dir().unwrap()), veiled(&door), veiled(neighbour)]);
            let mut child = start(build, &mut argv, &java, &[], game, &room, &[(door.clone(), false)]).unwrap();
            let (mut out, mut err) = (String::new(), String::new());
            child.stdout.take().unwrap().read_to_string(&mut out).unwrap();
            child.stderr.take().unwrap().read_to_string(&mut err).unwrap();
            let code = child.wait();
            println!("{home}\n{out}{err}код {code:?}");
            assert_eq!(code, Some(7), "{home}");
            assert!(!out.contains("FAIL"), "{home}");
            for line in ["arg=one \"two\" \\", "game=true", "moved=true", "real=true", "tmp=true", "home=true", "secret=false", "secretDir=false", "profile=false", "neighbour=false", "doorRead=true", "doorWrite=false", "net=true"] {
                assert!(out.contains(line), "{home}: {line}");
            }
        }
        for build in ["bmtest1", "bmtest2"] {
            let name = wide(format!("BMLauncher.{build}"));
            assert!(unsafe { windows_sys::Win32::Security::Isolation::DeleteAppContainerProfile(name.as_ptr()) } >= 0);
        }
        std::fs::remove_dir_all(&base).unwrap();
    }
}
