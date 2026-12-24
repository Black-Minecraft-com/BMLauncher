use super::diagnosis::{CrashKind, Finding};
use super::text::{jar_name, number_after};

pub(super) fn find_bad_java(lines: &[String]) -> Option<Finding> {
    let heap = lines.iter().any(|l| {
        l.contains("Could not reserve enough space for")
            || l.contains("Invalid maximum heap size")
            || l.contains("Initial heap size set to a larger value")
    });
    if heap {
        return None;
    }
    let old_forge = lines.iter().any(|l| {
        l.contains("ClassCastException") && l.contains("cannot be cast to") && l.contains("URLClassLoader")
    });
    if old_forge {
        let mut f = Finding::of(CrashKind::Java);
        f.java = Some(8);
        return Some(f);
    }
    let vm_failed = lines.iter().any(|l| {
        l.contains("Could not create the Java Virtual Machine")
            || l.contains("Error occurred during initialization of VM")
            || (l.contains("could not open") && l.contains("jvm.cfg"))
            || l.contains("Unrecognized VM option")
            || l.starts_with("Unrecognized option:")
    });
    let jvm_frame = lines.windows(2).any(|w| {
        w[0].contains("Problematic frame") && (w[1].contains("jvm.dll") || w[1].contains("libjvm"))
    }) || lines.iter().any(|l| l.contains("Problematic frame") && (l.contains("jvm.dll") || l.contains("libjvm")));
    (vm_failed || jvm_frame).then(|| Finding::of(CrashKind::BadJava))
}

pub(super) fn find_java(lines: &[String]) -> Option<Finding> {
    for l in lines {
        if l.contains("UnsupportedClassVersionError") || l.contains("compiled by a more recent version of the Java Runtime") {
            let mut f = Finding::of(CrashKind::Java);
            f.java = number_after(l, "class file version").filter(|v| *v > 44).map(|v| v - 44);
            return Some(f);
        }
    }
    None
}

pub(super) fn find_java_too_new(lines: &[String]) -> Option<Finding> {
    lines.iter().any(|l| l.contains("Unsupported class file major version")).then(|| Finding::of(CrashKind::JavaTooNew))
}

pub(super) fn find_corrupt(lines: &[String]) -> Option<Finding> {
    const SIGNS: &[&str] = &[
        "ZipException",
        "zip END header not found",
        "invalid LOC header",
        "invalid CEN header",
        "error in opening zip file",
        "zip file is empty",
        "ZipError",
        "Zip file is corrupt",
    ];
    for (i, l) in lines.iter().enumerate() {
        if !SIGNS.iter().any(|s| l.contains(s)) {
            continue;
        }
        let file = lines[i.saturating_sub(2)..(i + 3).min(lines.len())]
            .iter()
            .find_map(|x| jar_name(x));
        if file.is_some() {
            return Some(Finding { mod_file: file, ..Finding::of(CrashKind::CorruptFile) });
        }
    }
    None
}

pub(super) fn find_memory(lines: &[String]) -> Option<Finding> {
    if lines.iter().any(|l| {
        l.contains("Could not reserve enough space for")
            || l.contains("Invalid maximum heap size")
            || l.contains("Initial heap size set to a larger value")
    }) {
        return Some(Finding::of(CrashKind::TooMuchMemory));
    }
    if lines.iter().any(|l| l.contains("java.lang.OutOfMemoryError") || l.contains("Out of memory")) {
        return Some(Finding::of(CrashKind::OutOfMemory));
    }
    None
}
