use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use sha1::{Digest, Sha1};

use crate::launcher::paths;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StoredAccount {
    pub uuid: String,
    pub name: String,
    pub minecraft_token: String,
    pub minecraft_expires_at: i64,
    pub refresh_token: String,
    #[serde(default)]
    pub provider: String,
    #[serde(default)]
    pub client_token: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub msa_client_id: String,
}

pub const PROVIDER_ELY: &str = "ely";

impl StoredAccount {
    pub fn is_ely(&self) -> bool {
        self.provider == PROVIDER_ELY
    }
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct AccountsFile {
    #[serde(default)]
    accounts: Vec<StoredAccount>,
}

static LOCK: Mutex<()> = Mutex::new(());

const VAULT_FILE: &str = "accounts.dat";
const PORTABLE_VAULT_DIR: &str = "accounts";

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VaultStatus {
    pub encrypted: bool,
    pub portable: bool,
    pub other_computers: bool,
    pub unreadable: bool,
}

struct Vault {
    file: PathBuf,
    portable_dir: Option<PathBuf>,
}

impl Vault {
    fn locate() -> Result<Self, String> {
        let settings = paths::launcher_settings_dir()?;
        if !paths::DataLayout::current().is_portable() {
            return Ok(Self { file: settings.join(VAULT_FILE), portable_dir: None });
        }
        let dir = settings.join(PORTABLE_VAULT_DIR);
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let vault = Self { file: dir.join(format!("{}.dat", machine_key())), portable_dir: Some(dir) };
        vault.adopt_shared_file(&settings.join(VAULT_FILE));
        Ok(vault)
    }

    fn adopt_shared_file(&self, shared: &Path) {
        if self.file.exists() || !shared.is_file() {
            return;
        }
        let readable = std::fs::read(shared).ok().and_then(|raw| protect::open(&raw)).is_some();
        if readable {
            let _ = std::fs::rename(shared, &self.file);
        }
    }

    fn load(&self) -> Result<AccountsFile, ()> {
        let Ok(raw) = std::fs::read(&self.file) else {
            return Ok(AccountsFile::default());
        };
        protect::open(&raw)
            .and_then(|plain| serde_json::from_slice(&plain).ok())
            .ok_or(())
    }

    fn load_for_update(&self) -> AccountsFile {
        self.load().unwrap_or_else(|()| {
            self.set_aside_unreadable();
            AccountsFile::default()
        })
    }

    fn set_aside_unreadable(&self) {
        let stamp = chrono::Utc::now().format("%Y%m%d-%H%M%S");
        let aside = self.file.with_extension(format!("unreadable-{stamp}.dat"));
        let _ = std::fs::rename(&self.file, aside);
    }

    fn save(&self, file: &AccountsFile) -> Result<(), String> {
        let plain = serde_json::to_vec(file).map_err(|e| e.to_string())?;
        let sealed = protect::seal(&plain)?;
        let tmp = self.file.with_extension("tmp");
        std::fs::write(&tmp, sealed).map_err(|e| e.to_string())?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o600));
        }
        std::fs::rename(&tmp, &self.file).map_err(|e| e.to_string())
    }

    fn has_other_computers(&self) -> bool {
        let Some(dir) = &self.portable_dir else {
            return false;
        };
        let Ok(rd) = std::fs::read_dir(dir) else {
            return false;
        };
        rd.flatten().any(|e| {
            let p = e.path();
            p != self.file && p.extension().is_some_and(|x| x == "dat") && !is_set_aside(&p)
        })
    }

    fn status(&self) -> VaultStatus {
        VaultStatus {
            encrypted: protect::ENCRYPTED,
            portable: self.portable_dir.is_some(),
            other_computers: self.has_other_computers(),
            unreadable: self.load().is_err(),
        }
    }
}

fn is_set_aside(p: &Path) -> bool {
    p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.contains(".unreadable-"))
}

pub(crate) fn machine_key() -> String {
    let host = std::env::var("COMPUTERNAME").or_else(|_| std::env::var("HOSTNAME")).unwrap_or_default();
    let user = std::env::var("USERNAME").or_else(|_| std::env::var("USER")).unwrap_or_default();
    let digest = Sha1::digest(format!("{}/{}", host.to_lowercase(), user.to_lowercase()).as_bytes());
    digest.iter().take(6).map(|b| format!("{b:02x}")).collect()
}

#[cfg(windows)]
pub(crate) mod protect {
    use windows_sys::Win32::Foundation::{LocalFree, HLOCAL};
    use windows_sys::Win32::Security::Cryptography::{
        CryptProtectData, CryptUnprotectData, CRYPTPROTECT_UI_FORBIDDEN, CRYPT_INTEGER_BLOB,
    };

    pub const ENCRYPTED: bool = true;

    fn run(input: &[u8], seal: bool) -> Option<Vec<u8>> {
        let mut src = CRYPT_INTEGER_BLOB {
            cbData: input.len() as u32,
            pbData: input.as_ptr() as *mut u8,
        };
        let mut out = CRYPT_INTEGER_BLOB {
            cbData: 0,
            pbData: std::ptr::null_mut(),
        };
        let ok = unsafe {
            if seal {
                CryptProtectData(
                    &mut src,
                    std::ptr::null(),
                    std::ptr::null(),
                    std::ptr::null(),
                    std::ptr::null(),
                    CRYPTPROTECT_UI_FORBIDDEN,
                    &mut out,
                )
            } else {
                CryptUnprotectData(
                    &mut src,
                    std::ptr::null_mut(),
                    std::ptr::null(),
                    std::ptr::null(),
                    std::ptr::null(),
                    CRYPTPROTECT_UI_FORBIDDEN,
                    &mut out,
                )
            }
        };
        if ok == 0 || out.pbData.is_null() {
            return None;
        }
        let bytes = unsafe { std::slice::from_raw_parts(out.pbData, out.cbData as usize) }.to_vec();
        unsafe {
            LocalFree(out.pbData as HLOCAL);
        }
        Some(bytes)
    }

    pub fn seal(plain: &[u8]) -> Result<Vec<u8>, String> {
        run(plain, true).ok_or_else(|| "Windows не смог зашифровать аккаунты".to_string())
    }

    pub fn open(sealed: &[u8]) -> Option<Vec<u8>> {
        run(sealed, false)
    }
}

#[cfg(not(windows))]
pub(crate) mod protect {
    pub const ENCRYPTED: bool = false;

    pub fn seal(plain: &[u8]) -> Result<Vec<u8>, String> {
        Ok(plain.to_vec())
    }

    pub fn open(sealed: &[u8]) -> Option<Vec<u8>> {
        Some(sealed.to_vec())
    }
}

fn read() -> AccountsFile {
    Vault::locate().ok().and_then(|v| v.load().ok()).unwrap_or_default()
}

fn update(change: impl FnOnce(&mut AccountsFile)) -> Result<(), String> {
    let vault = Vault::locate()?;
    let mut file = vault.load_for_update();
    change(&mut file);
    vault.save(&file)
}

fn guard() -> std::sync::MutexGuard<'static, ()> {
    LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn list() -> Vec<StoredAccount> {
    let _g = guard();
    read().accounts
}

pub fn get(uuid: &str) -> Option<StoredAccount> {
    let _g = guard();
    read().accounts.into_iter().find(|a| a.uuid == uuid)
}

pub fn upsert(account: StoredAccount) -> Result<(), String> {
    let _g = guard();
    update(|file| {
        match file.accounts.iter_mut().find(|a| a.uuid == account.uuid) {
            Some(known) => *known = account,
            None => file.accounts.push(account),
        }
    })?;
    crate::launcher::discord::refresh();
    Ok(())
}

pub fn pin_msa_client_id(client_id: &str) -> Result<usize, String> {
    let _g = guard();
    let mut pinned = 0;
    update(|file| {
        for a in file.accounts.iter_mut().filter(|a| !a.is_ely() && a.msa_client_id.is_empty()) {
            a.msa_client_id = client_id.to_string();
            pinned += 1;
        }
    })?;
    Ok(pinned)
}

pub fn remove(uuid: &str) -> Result<(), String> {
    let _g = guard();
    update(|file| file.accounts.retain(|a| a.uuid != uuid))
}

pub fn vault_status() -> Result<VaultStatus, String> {
    let _g = guard();
    Ok(Vault::locate()?.status())
}
