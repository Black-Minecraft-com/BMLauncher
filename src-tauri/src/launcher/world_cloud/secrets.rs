use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

use serde::{Deserialize, Serialize};

use crate::launcher::{account_store, paths};

static LOCK: Mutex<()> = Mutex::new(());

const UNREADABLE: &str = "На этом компьютере нет сохранённого доступа к хранилищу — подключи его заново";

#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Secret {
    #[serde(skip_serializing_if = "String::is_empty")]
    pub password: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub key: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub passphrase: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub access: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub refresh: String,
    pub expires_at: i64,
}

impl std::fmt::Debug for Secret {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Secret(***)")
    }
}

pub struct Vault {
    file: PathBuf,
}

impl Vault {
    pub fn at(file: PathBuf) -> Self {
        Self { file }
    }

    fn locate() -> Result<Self, String> {
        let dir = paths::launcher_settings_dir()?;
        let name = if paths::DataLayout::current().is_portable() {
            format!("world-storages-{}.dat", account_store::machine_key())
        } else {
            "world-storages.dat".to_string()
        };
        Ok(Self::at(dir.join(name)))
    }

    fn load(&self) -> Result<BTreeMap<String, Secret>, String> {
        let raw = match std::fs::read(&self.file) {
            Ok(r) => r,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(BTreeMap::new()),
            Err(e) => return Err(e.to_string()),
        };
        seal::open(&raw).and_then(|p| serde_json::from_slice(&p).ok()).ok_or_else(|| UNREADABLE.to_string())
    }

    pub fn get(&self, id: &str) -> Result<Secret, String> {
        self.load()?.remove(id).ok_or_else(|| UNREADABLE.to_string())
    }

    pub fn change(&self, edit: impl FnOnce(&mut BTreeMap<String, Secret>)) -> Result<(), String> {
        let mut all = match self.load() {
            Ok(all) => all,
            Err(_) => {
                let stamp = chrono::Utc::now().format("%Y%m%d-%H%M%S");
                let _ = std::fs::rename(&self.file, self.file.with_extension(format!("unreadable-{stamp}.dat")));
                BTreeMap::new()
            }
        };
        edit(&mut all);
        let sealed = seal::seal(&serde_json::to_vec(&all).map_err(|e| e.to_string())?)?;
        let tmp = self.file.with_extension("tmp");
        write_private(&tmp, &sealed)?;
        std::fs::rename(&tmp, &self.file).map_err(|e| e.to_string())
    }
}

fn write_private(path: &Path, data: &[u8]) -> Result<(), String> {
    use std::io::Write;
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    options.open(path).and_then(|mut f| f.write_all(data)).map_err(|e| e.to_string())
}

#[cfg(windows)]
use crate::launcher::account_store::protect as seal;

#[cfg(not(windows))]
mod seal {
    use std::path::PathBuf;

    fn key_path() -> Result<PathBuf, String> {
        let dir = dirs::config_dir().ok_or("Не нашёл папку настроек пользователя")?.join("bm-launcher-keys");
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        Ok(dir.join("world-storages.key"))
    }

    pub fn seal(plain: &[u8]) -> Result<Vec<u8>, String> {
        super::keyfile::seal(plain, &key_path()?)
    }

    pub fn open(sealed: &[u8]) -> Option<Vec<u8>> {
        super::keyfile::open(sealed, &key_path().ok()?)
    }
}

#[cfg(any(test, not(windows)))]
pub mod keyfile {
    use std::path::Path;

    use rand::RngCore;
    use ring::aead::{Aad, LessSafeKey, Nonce, UnboundKey, AES_256_GCM, NONCE_LEN};

    fn key(bytes: &[u8]) -> Option<LessSafeKey> {
        UnboundKey::new(&AES_256_GCM, bytes).ok().map(LessSafeKey::new)
    }

    pub fn seal(plain: &[u8], key_file: &Path) -> Result<Vec<u8>, String> {
        let bytes = match std::fs::read(key_file) {
            Ok(b) if b.len() == 32 => b,
            _ => {
                let mut b = vec![0u8; 32];
                rand::thread_rng().fill_bytes(&mut b);
                super::write_private(key_file, &b)?;
                b
            }
        };
        let mut nonce = [0u8; NONCE_LEN];
        rand::thread_rng().fill_bytes(&mut nonce);
        let mut body = plain.to_vec();
        key(&bytes)
            .and_then(|k| k.seal_in_place_append_tag(Nonce::assume_unique_for_key(nonce), Aad::empty(), &mut body).ok())
            .ok_or("Не получилось зашифровать доступ к хранилищу")?;
        Ok([nonce.to_vec(), body].concat())
    }

    pub fn open(sealed: &[u8], key_file: &Path) -> Option<Vec<u8>> {
        let key = key(&std::fs::read(key_file).ok()?)?;
        let (nonce, body) = sealed.split_at_checked(NONCE_LEN)?;
        let mut body = body.to_vec();
        let plain = key.open_in_place(Nonce::try_assume_unique_for_key(nonce).ok()?, Aad::empty(), &mut body).ok()?;
        Some(plain.to_vec())
    }
}

fn guard() -> MutexGuard<'static, ()> {
    LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn get(id: &str) -> Result<Secret, String> {
    let _g = guard();
    Vault::locate()?.get(id)
}

pub fn put(id: &str, secret: &Secret) -> Result<(), String> {
    let _g = guard();
    Vault::locate()?.change(|all| {
        all.insert(id.to_string(), secret.clone());
    })
}

pub fn remove(id: &str) -> Result<(), String> {
    let _g = guard();
    Vault::locate()?.change(|all| {
        all.remove(id);
    })
}
