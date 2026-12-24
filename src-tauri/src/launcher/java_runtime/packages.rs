use serde_json::Value;

pub(super) enum Checksum {
    Sha256(String),
    Sha1(String),
}

pub(super) struct JrePackage {
    pub(super) url: String,
    pub(super) checksum: Checksum,
}

pub(super) fn checksum_text(c: &Checksum) -> String {
    match c {
        Checksum::Sha256(h) => format!("sha256:{}", h.to_lowercase()),
        Checksum::Sha1(h) => format!("sha1:{}", h.to_lowercase()),
    }
}

pub(super) fn is_hex(s: &str, len: usize) -> bool {
    s.len() == len && s.bytes().all(|b| b.is_ascii_hexdigit())
}

fn arm(intel: bool) -> bool {
    cfg!(target_arch = "aarch64") && !intel
}

fn zip_archives() -> bool {
    cfg!(windows)
}

async fn get_json(client: &reqwest::Client, url: &str) -> Result<Value, String> {
    crate::launcher::haul::send(client.get(url))
        .await?
        .map_err(|e| e.to_string())?
        .error_for_status()
        .map_err(|e| e.to_string())?
        .json()
        .await
        .map_err(|e| e.to_string())
}

async fn temurin_package(client: &reqwest::Client, major: u32, intel: bool) -> Result<JrePackage, String> {
    let os = if cfg!(windows) {
        "windows"
    } else if cfg!(target_os = "macos") {
        "mac"
    } else {
        "linux"
    };
    let arch = if arm(intel) { "aarch64" } else { "x64" };
    let url = format!(
        "https://api.adoptium.net/v3/assets/latest/{major}/hotspot?architecture={arch}&image_type=jre&os={os}&vendor=eclipse"
    );
    let v = get_json(client, &url).await?;
    let pkg = v
        .as_array()
        .and_then(|a| a.first())
        .and_then(|x| x.get("binary"))
        .and_then(|b| b.get("package"))
        .ok_or("Temurin: нет сборки JRE для этой системы")?;
    let link = pkg.get("link").and_then(|x| x.as_str()).ok_or("Temurin: нет ссылки")?;
    let sum = pkg.get("checksum").and_then(|x| x.as_str()).ok_or("Temurin: нет контрольной суммы")?;
    Ok(JrePackage { url: link.into(), checksum: Checksum::Sha256(sum.into()) })
}

async fn zulu_package(client: &reqwest::Client, major: u32, intel: bool) -> Result<JrePackage, String> {
    let os = if cfg!(windows) {
        "windows"
    } else if cfg!(target_os = "macos") {
        "macos"
    } else {
        "linux"
    };
    let arch = if arm(intel) { "aarch64" } else { "x64" };
    let archive = if zip_archives() { "zip" } else { "tar.gz" };
    let libc = if os == "linux" { "&lib_c_type=glibc" } else { "" };
    let url = format!(
        "https://api.azul.com/metadata/v1/zulu/packages/?java_version={major}&os={os}&arch={arch}&archive_type={archive}&java_package_type=jre&javafx_bundled=false&latest=true&release_status=ga&availability_types=CA{libc}&page_size=50"
    );
    let v = get_json(client, &url).await?;
    let version = |x: &Value| -> Vec<u64> {
        x.get("distro_version")
            .and_then(|d| d.as_array())
            .map(|d| d.iter().filter_map(|n| n.as_u64()).collect())
            .unwrap_or_default()
    };
    let best = v
        .as_array()
        .and_then(|a| a.iter().max_by(|a, b| version(a).cmp(&version(b))))
        .ok_or("Zulu: нет сборки JRE для этой системы")?;
    let uuid = best.get("package_uuid").and_then(|x| x.as_str()).ok_or("Zulu: нет id пакета")?;
    if !uuid.chars().all(|c| c.is_ascii_hexdigit() || c == '-') {
        return Err("Zulu: странный id пакета".into());
    }
    let detail = get_json(client, &format!("https://api.azul.com/metadata/v1/zulu/packages/{uuid}")).await?;
    let link = detail.get("download_url").and_then(|x| x.as_str()).ok_or("Zulu: нет ссылки")?;
    let sum = detail.get("sha256_hash").and_then(|x| x.as_str()).ok_or("Zulu: нет контрольной суммы")?;
    Ok(JrePackage { url: link.into(), checksum: Checksum::Sha256(sum.into()) })
}

async fn liberica_package(client: &reqwest::Client, major: u32, intel: bool) -> Result<JrePackage, String> {
    let os = if cfg!(windows) {
        "windows"
    } else if cfg!(target_os = "macos") {
        "macos"
    } else {
        "linux"
    };
    let arch = if arm(intel) { "arm" } else { "x86" };
    let archive = if zip_archives() { "zip" } else { "tar.gz" };
    let url = format!(
        "https://api.bell-sw.com/v1/liberica/releases?version-feature={major}&os={os}&arch={arch}&bitness=64&package-type={archive}&bundle-type=jre&version-modifier=latest"
    );
    let v = get_json(client, &url).await?;
    let version = |x: &Value| -> Vec<u64> {
        ["featureVersion", "interimVersion", "updateVersion", "patchVersion", "buildVersion"]
            .iter()
            .map(|k| x.get(*k).and_then(|n| n.as_u64()).unwrap_or(0))
            .collect()
    };
    let best = v
        .as_array()
        .and_then(|a| {
            a.iter()
                .filter(|x| x.get("FX").and_then(|f| f.as_bool()) != Some(true))
                .max_by(|a, b| version(a).cmp(&version(b)))
        })
        .ok_or("Liberica: нет сборки JRE для этой системы")?;
    let link = best.get("downloadUrl").and_then(|x| x.as_str()).ok_or("Liberica: нет ссылки")?;
    let sum = best.get("sha1").and_then(|x| x.as_str()).ok_or("Liberica: нет контрольной суммы")?;
    Ok(JrePackage { url: link.into(), checksum: Checksum::Sha1(sum.into()) })
}

async fn sapmachine_package(client: &reqwest::Client, major: u32, intel: bool) -> Result<JrePackage, String> {
    let key = if cfg!(windows) {
        "windows-x64"
    } else if cfg!(target_os = "macos") {
        if arm(intel) { "macos-aarch64" } else { "macos-x64" }
    } else if arm(intel) {
        "linux-aarch64"
    } else {
        "linux-x64"
    };
    let v = get_json(client, "https://sap.github.io/SapMachine/assets/data/sapmachine-releases-latest.json").await?;
    let jre = v
        .get(major.to_string())
        .and_then(|m| m.get("releases"))
        .and_then(|r| r.as_array())
        .and_then(|r| r.first())
        .and_then(|r| r.get("jre"))
        .and_then(|j| j.get(key))
        .ok_or("SapMachine: нет сборки JRE для этой системы")?;
    let link = jre.get("url").and_then(|x| x.as_str()).ok_or("SapMachine: нет ссылки")?;
    let sum = jre
        .get("checksum")
        .and_then(|x| x.as_str())
        .and_then(|s| s.strip_prefix("sha256 "))
        .ok_or("SapMachine: нет контрольной суммы")?;
    Ok(JrePackage { url: link.into(), checksum: Checksum::Sha256(sum.trim().into()) })
}

pub(super) fn java_client() -> Result<reqwest::Client, String> {
    crate::launcher::net::client_builder_as(crate::launcher::net::Service::Java, "BMLauncher")?
        .timeout(std::time::Duration::from_secs(600))
        .build()
        .map_err(|e| e.to_string())
}

pub(super) async fn vendor_package(client: &reqwest::Client, vendor: &str, major: u32, intel: bool) -> Result<JrePackage, String> {
    match vendor {
        "temurin" => temurin_package(client, major, intel).await,
        "zulu" => zulu_package(client, major, intel).await,
        "liberica" => liberica_package(client, major, intel).await,
        _ => sapmachine_package(client, major, intel).await,
    }
}

pub async fn latest_checksum(vendor: &str, major: u32, intel: bool) -> Result<String, String> {
    let pkg = vendor_package(&java_client()?, vendor, major, intel).await?;
    Ok(checksum_text(&pkg.checksum))
}
