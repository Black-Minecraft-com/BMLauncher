use std::path::Path;

use crate::launcher::java_resolve::JavaSource;

use super::diagnosis::{CrashKind, Diagnosis};
use super::exam::{Scene, examine};
use super::loaders::log_needs;
use super::steps::Memory;

fn crash(lines: &[String], has_report: bool) -> Option<Diagnosis> {
    crash_in(lines, has_report, false)
}

fn crash_in(lines: &[String], has_report: bool, boxed: bool) -> Option<Diagnosis> {
    examine(&Scene {
        row_id: "row",
        game_dir: Path::new("no-such-dir"),
        loader: Some("fabric"),
        game: Some("1.21.1"),
        lines,
        has_report,
        code: 1,
        quick: true,
        tweaked: false,
        locked: false,
        boxed,
        memory: Memory::default(),
        java_source: JavaSource::Launcher,
        java_path: Path::new("java"),
    })
}

fn lines(s: &str) -> Vec<String> {
    s.lines().map(str::to_string).collect()
}

#[test]
fn bad_java_vm_init() {
    let l = lines("Error occurred during initialization of VM\nCould not create the Java Virtual Machine.");
    assert_eq!(crash(&l, false).unwrap().kind, CrashKind::BadJava);
}

#[test]
fn bad_java_heap_is_memory() {
    let l = lines("Error occurred during initialization of VM\nCould not reserve enough space for 4194304KB object heap");
    assert_eq!(crash(&l, false).unwrap().kind, CrashKind::TooMuchMemory);
}

#[test]
fn bad_java_jvm_frame() {
    let l = lines("# Problematic frame:\n# V  [jvm.dll+0x3c1a2b]");
    assert_eq!(crash(&l, false).unwrap().kind, CrashKind::BadJava);
}

#[test]
fn bad_java_driver_frame_is_not_java() {
    let l = lines("# Problematic frame:\n# C  [atio6axx.dll+0x1a2b]");
    assert_ne!(crash(&l, false).map(|f| f.kind), Some(CrashKind::BadJava));
}

#[test]
fn old_forge_on_new_java() {
    let l = lines("java.lang.ClassCastException: class jdk.internal.loader.ClassLoaders$AppClassLoader cannot be cast to class java.net.URLClassLoader");
    let f = crash(&l, false).unwrap();
    assert_eq!(f.kind, CrashKind::Java);
    assert_eq!(f.java, Some(8));
}

const EMOTECRAFT_LOG: &str = "[23:57:10] [main/ERROR]: Incompatible mods found!
net.fabricmc.loader.impl.FormattedException: Some of your mods are incompatible with the game or each other!
A potential solution has been determined, this may resolve your problem:
\t - Install fabric-command-api-v2, any version.
\t - Install fabric-key-mapping-api-v1, any version.
\t - Install fabric-message-api-v1, any version.
\t - Install fabric-sound-api-v1, any version.
\t - Replace mod 'Player Animation Library' (player_animation_library) 1.2.10+mc.26.1 with version 1.3.0 or later.
More details:
\t - Mod 'Emotecraft' (emotecraft) 3.6.0-b.build.182 requires any version of fabric-command-api-v2, which is missing!
\t - Mod 'Emotecraft' (emotecraft) 3.6.0-b.build.182 requires any version of fabric-key-mapping-api-v1, which is missing!
\t - Mod 'Emotecraft' (emotecraft) 3.6.0-b.build.182 requires any version of fabric-message-api-v1, which is missing!
\t - Mod 'Emotecraft' (emotecraft) 3.6.0-b.build.182 requires any version of fabric-sound-api-v1, which is missing!
\t - Mod 'Emotecraft' (emotecraft) 3.6.0-b.build.182 requires version 1.3.0 or later of mod 'Player Animation Library' (player_animation_library), but only the wrong version is present: 1.2.10+mc.26.1!
\t - Mod 'Player Animation Library' (player_animation_library) 1.2.10+mc.26.1 requires any version of fabric-command-api-v2, which is missing!
\tat net.fabricmc.loader.impl.FormattedException.ofLocalized(FormattedException.java:51)";

#[test]
fn emotecraft_log_lists_fabric_api_and_old_animation_library() {
    let l = lines(EMOTECRAFT_LOG);
    let f = crash(&l, false).unwrap();
    assert_eq!(f.kind, CrashKind::MissingDependency);
    assert_eq!(f.mod_name.as_deref(), Some("Emotecraft"));
    let needs = log_needs(&l, false);
    assert_eq!(needs.len(), 2);
    assert_eq!(needs[0].id, "fabric-api");
    assert_eq!(needs[0].name.as_deref(), Some("Fabric API"));
    assert!(needs[0].have.is_none());
    assert_eq!(needs[0].by, vec!["Emotecraft".to_string(), "Player Animation Library".to_string()]);
    assert_eq!(needs[1].id, "player_animation_library");
    assert_eq!(needs[1].name.as_deref(), Some("Player Animation Library"));
    assert_eq!(needs[1].min.as_deref(), Some("1.3.0"));
    assert_eq!(needs[1].have.as_deref(), Some("1.2.10+mc.26.1"));
    let quilt = log_needs(&l, true);
    assert_eq!(quilt[0].id, "qsl");
}

#[test]
fn fabric_missing() {
    let l = lines("Unmet dependency listing:\n\t - Mod 'Sodium Extra' (sodium-extra) 0.4.18 requires any version of sodium, which is missing!");
    let f = crash(&l, false).unwrap();
    assert_eq!(f.kind, CrashKind::MissingDependency);
    assert_eq!(f.mod_id.as_deref(), Some("sodium-extra"));
    assert_eq!(f.dependency_id.as_deref(), Some("sodium"));
}

#[test]
fn fabric_wrong_mc() {
    let l = lines("\t - Mod 'Xaero' (xaero) 1.0 requires version 1.20.4 of 'Minecraft' (minecraft), but only the wrong version is present: 1.20.1!");
    let f = crash(&l, false).unwrap();
    assert_eq!(f.kind, CrashKind::WrongVersion);
    assert_eq!(f.need.as_deref(), Some("1.20.4"));
    assert_eq!(f.have.as_deref(), Some("1.20.1"));
}

#[test]
fn fabric_conflict_prefers_remove_hint() {
    let l = lines("\t - Remove mod 'OptiFabric' (optifabric).\n\t - Mod 'Sodium' (sodium) 0.5.3 is incompatible with any version of mod 'OptiFabric' (optifabric), but version 1.13 is present!");
    let f = crash(&l, false).unwrap();
    assert_eq!(f.kind, CrashKind::Conflict);
    assert_eq!(f.mod_id.as_deref(), Some("optifabric"));
    assert_eq!(f.dependency_id.as_deref(), Some("sodium"));
}

#[test]
fn forge_missing() {
    let l = lines("Missing or unsupported mandatory dependencies:\n\tMod ID: 'architectury', Requested by: 'rei', Expected range: '[9.1.12,)', Actual version: '[MISSING]'");
    let f = crash(&l, false).unwrap();
    assert_eq!(f.kind, CrashKind::MissingDependency);
    assert_eq!(f.mod_id.as_deref(), Some("rei"));
    assert_eq!(f.dependency_id.as_deref(), Some("architectury"));
}

#[test]
fn java_version() {
    let l = lines("java.lang.UnsupportedClassVersionError: net/minecraft/client/main/Main has been compiled by a more recent version of the Java Runtime (class file version 65.0)");
    let f = crash(&l, false).unwrap();
    assert_eq!(f.kind, CrashKind::Java);
    assert_eq!(f.java, Some(21));
}

#[test]
fn corrupt_jar() {
    let l = lines("Error analyzing [C:\\mc\\mods\\broken-mod-1.0.jar]: java.util.zip.ZipException: zip END header not found");
    let f = crash(&l, false).unwrap();
    assert_eq!(f.kind, CrashKind::CorruptFile);
    assert_eq!(f.mod_file.as_deref(), Some("broken-mod-1.0.jar"));
}

#[test]
fn memory() {
    let l = lines("Exception in thread \"Render thread\" java.lang.OutOfMemoryError: Java heap space");
    assert_eq!(crash(&l, false).unwrap().kind, CrashKind::OutOfMemory);
}

#[test]
fn suspected() {
    let l = lines("Suspected Mods: Iris (iris), Sodium (sodium)");
    let f = crash(&l, true).unwrap();
    assert_eq!(f.kind, CrashKind::ModError);
    assert_eq!(f.mod_id.as_deref(), Some("iris"));
}

#[test]
fn clean_exit_is_quiet() {
    let l = lines("[Render thread/INFO]: Stopping!");
    assert!(crash(&l, false).is_none());
}

#[test]
fn a_shut_sandbox_door_is_not_the_fault_of_a_mod() {
    let l = lines("---- Minecraft Crash Report ----\nDescription: Loading JNA\njava.lang.NoClassDefFoundError: Could not initialize class com.sun.jna.Native\nCaused by: java.lang.UnsatisfiedLinkError: Failed to create temporary file: Отказано в доступе\n\tat knot//com.example.lamps.Swap.update(Swap.java:39)");
    assert_eq!(crash_in(&l, true, true).unwrap().kind, CrashKind::Sandbox);
    assert_ne!(crash_in(&l, true, false).unwrap().kind, CrashKind::Sandbox);
}
