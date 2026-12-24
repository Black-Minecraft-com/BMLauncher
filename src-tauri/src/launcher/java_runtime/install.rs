use serde::Serialize;
use tauri::{AppHandle, Emitter};

use crate::launcher::console_bus;
use crate::launcher::haul;
use crate::launcher::jobs::{self, Kind, Spec, Task};
use crate::launcher::paths;

use super::archive::{discover_java_home, extract_tar_gz, extract_zip, move_java_home, verify_checksum};
use super::installed::{PACKAGE_MARK, parse_runtime_key, runtime_key};
use super::packages::{Checksum, checksum_text, is_hex, java_client, vendor_package};
use super::rosetta::{intel_java_possible, is_intel_key};
use super::strip::JavaStrip;
use super::vendors::{JAVA_VENDORS, vendor_name};

const JAVA_PROGRESS_EMIT_INTERVAL: std::time::Duration = std::time::Duration::from_millis(120);

const PHASE: &str = "java";

fn spec(vendor: &str, major: u32) -> Spec {
    Spec::new(Kind::Java, format!("{} {major}", vendor_name(vendor)))
}

pub async fn install_vendor_runtime(app: &AppHandle, vendor: String, major: u32) -> Result<(), String> {
    let spec = spec(vendor.trim(), major).retry(Task::JavaVendor { vendor: vendor.clone(), major });
    jobs::run(app, spec, install_vendor_runtime_with(app, vendor, major, false, Some(PHASE), true)).await
}

pub async fn update_vendor_runtime(app: &AppHandle, vendor: &str, major: u32, intel: bool) -> Result<(), String> {
    jobs::run(app, spec(vendor, major), install_vendor_runtime_with(app, vendor.to_string(), major, intel, Some(PHASE), false)).await
}

pub async fn install_vendor_runtime_with(
    app: &AppHandle,
    vendor: String,
    major: u32,
    intel: bool,
    strip_phase: Option<&str>,
    report: bool,
) -> Result<(), String> {
    let intel = intel && intel_java_possible();
    let vendor = vendor.trim();
    let Some((_, name, majors)) = JAVA_VENDORS.iter().find(|(id, _, _)| *id == vendor) else {
        return Err("Неизвестный поставщик Java".into());
    };
    if vendor != "temurin" && !majors.contains(&major) {
        return Err(format!("{name} не выпускает JRE {major}"));
    }
    let key = runtime_key(vendor, major, intel);
    let slot = jobs::hold(format!("java:{key}")).await?;
    if slot.waited && paths::launcher_java_vers_root()?.join(&key).join(PACKAGE_MARK).is_file() {
        return Ok(());
    }
    let client = java_client()?;
    if report {
        emit_java_install_progress(app, "download", None, None);
    }
    let pkg = vendor_package(&client, vendor, major, intel).await?;
    if !pkg.url.starts_with("https://") {
        return Err(format!("{name}: небезопасная ссылка на загрузку"));
    }
    let ok = match &pkg.checksum {
        Checksum::Sha256(h) => is_hex(h, 64),
        Checksum::Sha1(h) => is_hex(h, 40),
    };
    if !ok {
        return Err(format!("{name}: неверная контрольная сумма в ответе"));
    }
    let strip = strip_phase.map(|phase| JavaStrip { phase, name, major });
    download_verify_install(app, &client, &key, &pkg.url, &pkg.checksum, strip.as_ref(), report).await?;
    console_bus::push(app, format!("{name} JRE {major}{} установлена", if intel { " (Intel, через Rosetta)" } else { "" }));
    Ok(())
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct JavaInstallProgressPayload {
    phase: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    downloaded: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    total: Option<u64>,
}

fn emit_java_install_progress(
    app: &AppHandle,
    phase: &str,
    downloaded: Option<u64>,
    total: Option<u64>,
) {
    let _ = app.emit(
        "java-install-progress",
        JavaInstallProgressPayload {
            phase: phase.into(),
            downloaded,
            total,
        },
    );
}

pub async fn install_runtime(app: &AppHandle, meta_key: String) -> Result<(), String> {
    let key = meta_key.trim();
    let Some((vendor, major)) = parse_runtime_key(key) else {
        return Err("Некорректный ключ рантайма".into());
    };
    let maker = vendor.unwrap_or("temurin");
    let spec = spec(maker, major).retry(Task::Java { meta_key: key.to_string() });
    jobs::run(app, spec, install_vendor_runtime_with(app, maker.to_string(), major, is_intel_key(key), Some(PHASE), true)).await?;
    if vendor.is_none() {
        let old = paths::launcher_java_vers_root()?.join(key);
        if old.exists() {
            let _ = std::fs::remove_dir_all(&old);
        }
        console_bus::push(app, format!("Старая папка Java {key} заменена на Eclipse Temurin {major}"));
    }
    Ok(())
}

async fn download_verify_install(
    app: &AppHandle,
    client: &reqwest::Client,
    key: &str,
    url: &str,
    checksum: &Checksum,
    strip: Option<&JavaStrip<'_>>,
    report: bool,
) -> Result<(), String> {
    console_bus::push(app, format!("GET {}", url));
    let told = std::sync::Mutex::new((0u64, None::<u64>, None::<std::time::Instant>));
    let tell = |downloaded: u64, total: Option<u64>| {
        if report {
            emit_java_install_progress(app, "download", Some(downloaded), total);
        }
        if let Some(s) = strip {
            s.download(app, downloaded, total);
        }
    };
    let watch = |downloaded: u64, total: Option<u64>| {
        let mut last = told.lock().unwrap_or_else(|p| p.into_inner());
        (last.0, last.1) = (downloaded, total);
        if last.2.is_some_and(|t| t.elapsed() < JAVA_PROGRESS_EMIT_INTERVAL) {
            return;
        }
        last.2 = Some(std::time::Instant::now());
        tell(downloaded, total);
    };
    let sum = match checksum {
        Checksum::Sha256(h) => haul::Sum::Sha256(h.to_lowercase()),
        Checksum::Sha1(h) => haul::Sum::sha1(h),
    };
    let buf = haul::bytes_with(client, &[url.to_string()], &sum, &watch).await?;
    let (downloaded, total, _) = *told.lock().unwrap_or_else(|p| p.into_inner());
    tell(downloaded, total);
    let slice = buf.as_slice();
    verify_checksum(slice, checksum)?;

    if report {

        emit_java_install_progress(app, "extract", None, None);

    }
    if let Some(s) = strip {
        s.unpack(app);
    }

    let staging = std::env::temp_dir().join(format!("blau-jre-{}-{}", key, rand::random::<u64>()));
    if staging.exists() {
        let _ = std::fs::remove_dir_all(&staging);
    }
    std::fs::create_dir_all(&staging).map_err(|e| e.to_string())?;

    let url_l = url.to_lowercase();
    let dest_root = paths::launcher_java_vers_root()?.join(key);
    let unpacked = if url_l.ends_with(".zip") { extract_zip(slice, &staging) } else { extract_tar_gz(slice, &staging) };
    let moved = unpacked.and_then(|()| discover_java_home(&staging)).and_then(|home| {
        if jobs::cancelled() {
            return Err(jobs::CANCELLED.into());
        }
        move_java_home(&home, &dest_root)
    });
    let _ = std::fs::remove_dir_all(&staging);
    moved?;
    let _ = std::fs::write(dest_root.join(PACKAGE_MARK), checksum_text(checksum));

    let exe = dest_root.join("bin").join(paths::java_bin_filename());
    console_bus::push(
        app,
        format!(
            "JRE {} установлена: {}",
            key,
            paths::path_for_display(&exe)
        ),
    );
    Ok(())
}
