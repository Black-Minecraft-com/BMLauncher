use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use russh::client::{self, Handle, KeyboardInteractiveAuthResponse};
use russh::keys::{decode_secret_key, HashAlg, PrivateKeyWithHashAlg, PublicKeyOrCertificate};
use russh_sftp::client::{Config, SftpSession};
use russh_sftp::protocol::StatusCode;

use super::super::config::Storage;
use super::super::secrets::Secret;
use super::super::transfer::{LocalFile, Meter};
use super::{connect_tcp, segments, Fault, RemoteFile, DENIED, GONE, PART, SPOILED, UNREACHABLE};

struct Guard {
    pin: Option<String>,
    seen: Arc<Mutex<Option<String>>>,
}

impl client::Handler for Guard {
    type Error = russh::Error;

    async fn check_server_key(&mut self, shown: &PublicKeyOrCertificate) -> Result<bool, Self::Error> {
        let fingerprint = match shown {
            PublicKeyOrCertificate::PublicKey { key, .. } => key.fingerprint(HashAlg::Sha256).to_string(),
            PublicKeyOrCertificate::Certificate(c) => c.public_key().fingerprint(HashAlg::Sha256).to_string(),
        };
        if self.pin.as_deref() == Some(fingerprint.as_str()) {
            return Ok(true);
        }
        *self.seen.lock().unwrap_or_else(|e| e.into_inner()) = Some(fingerprint);
        Ok(false)
    }
}

pub struct Sftp {
    _ssh: Handle<Guard>,
    sftp: SftpSession,
    dir: String,
}

fn failed(e: russh_sftp::client::error::Error) -> Fault {
    use russh_sftp::client::error::Error;
    match &e {
        Error::Status(s) if s.status_code == StatusCode::NoSuchFile => GONE.into(),
        Error::Status(s) if s.status_code == StatusCode::PermissionDenied => "Сервер не разрешает писать в эту папку".into(),
        _ => Fault::Text(format!("Связь с хранилищем оборвалась: {e}")),
    }
}

fn read_key(secret: &Secret) -> Result<russh::keys::PrivateKey, String> {
    let pass = Some(secret.passphrase.as_str()).filter(|p| !p.is_empty());
    decode_secret_key(&secret.key, pass).map_err(|_| "Не получилось открыть ключ SSH — проверь файл и пароль от ключа".to_string())
}

pub fn check_key(secret: &Secret) -> Result<(), String> {
    read_key(secret).map(|_| ())
}

async fn sign_in(ssh: &mut Handle<Guard>, user: &str, secret: &Secret) -> Result<bool, Fault> {
    let lost = |_: russh::Error| Fault::from(UNREACHABLE);
    if !secret.key.is_empty() {
        let key = Arc::new(read_key(secret)?);
        let hash = if key.algorithm().is_rsa() { ssh.best_supported_rsa_hash().await.map_err(lost)?.flatten() } else { None };
        return Ok(ssh.authenticate_publickey(user, PrivateKeyWithHashAlg::new(key, hash)).await.map_err(lost)?.success());
    }
    if ssh.authenticate_password(user, &secret.password).await.map_err(lost)?.success() {
        return Ok(true);
    }
    let mut step = ssh.authenticate_keyboard_interactive_start(user, None).await.map_err(lost)?;
    for _ in 0..4 {
        match step {
            KeyboardInteractiveAuthResponse::Success => return Ok(true),
            KeyboardInteractiveAuthResponse::Failure { .. } => return Ok(false),
            KeyboardInteractiveAuthResponse::InfoRequest { prompts, .. } => {
                let answers = prompts.iter().map(|_| secret.password.clone()).collect();
                step = ssh.authenticate_keyboard_interactive_respond(answers).await.map_err(lost)?;
            }
        }
    }
    Ok(false)
}

impl Sftp {
    pub async fn open(storage: &Storage, secret: &Secret) -> Result<Self, Fault> {
        let limit = Duration::from_secs(45);
        tokio::time::timeout(limit, Self::dial(storage, secret)).await.unwrap_or_else(|_| Err(UNREACHABLE.into()))
    }

    async fn dial(storage: &Storage, secret: &Secret) -> Result<Self, Fault> {
        let tcp = connect_tcp(&storage.host, storage.port_or_default()).await?;
        let config = client::Config {
            keepalive_interval: Some(Duration::from_secs(20)),
            nodelay: true,
            ..Default::default()
        };
        let seen = Arc::new(Mutex::new(None));
        let guard = Guard { pin: storage.pin.clone(), seen: seen.clone() };
        let mut ssh = client::connect_stream(Arc::new(config), tcp, guard).await.map_err(|e| {
            match seen.lock().unwrap_or_else(|e| e.into_inner()).take() {
                Some(fingerprint) => Fault::Untrusted { fingerprint, changed: storage.pin.is_some() },
                None => Fault::Text(format!("Сервер не похож на SFTP: {e}")),
            }
        })?;
        if !sign_in(&mut ssh, storage.user.trim(), secret).await? {
            return Err(DENIED.into());
        }
        let no_sftp = |_| Fault::from("Вход получился, но SFTP на этом сервере выключен");
        let channel = ssh.channel_open_session().await.map_err(no_sftp)?;
        channel.request_subsystem(true, "sftp").await.map_err(no_sftp)?;
        let config = Config { request_timeout_secs: 60, ..Default::default() };
        let sftp = SftpSession::new_with_config(channel.into_stream(), config).await.map_err(failed)?;
        let mut dir = if storage.path.trim().starts_with('/') { String::new() } else { ".".to_string() };
        for part in segments(&storage.path)? {
            dir = format!("{dir}/{part}");
            if !sftp.try_exists(dir.as_str()).await.map_err(failed)? {
                sftp.create_dir(dir.as_str()).await.map_err(failed)?;
            }
        }
        Ok(Self { _ssh: ssh, sftp, dir })
    }

    fn at(&self, name: &str) -> String {
        format!("{}/{name}", self.dir)
    }

    pub async fn list(&mut self) -> Result<Vec<RemoteFile>, Fault> {
        Ok(self
            .sftp
            .read_dir(self.dir.as_str())
            .await
            .map_err(failed)?
            .filter(|e| !e.file_type().is_dir())
            .map(|e| RemoteFile { id: e.file_name(), name: e.file_name(), size: e.metadata().size.unwrap_or(0) })
            .collect())
    }

    pub async fn put(&mut self, name: &str, file: &LocalFile, meter: &Meter) -> Result<(), Fault> {
        let part = self.at(&format!("{name}{PART}"));
        let sent = self.write(&part, file, meter).await;
        if sent.is_err() {
            let _ = tokio::time::timeout(Duration::from_secs(10), self.sftp.remove_file(part.as_str())).await;
            return sent;
        }
        self.sftp.rename(part, self.at(name)).await.map_err(failed)
    }

    async fn write(&self, part: &str, file: &LocalFile, meter: &Meter) -> Result<(), Fault> {
        let mut src = tokio::fs::File::open(&file.path).await.map_err(|e| e.to_string())?;
        let mut dst = self.sftp.create(part).await.map_err(failed)?;
        meter.pump(&mut src, &mut dst).await?;
        dst.close().await.map_err(|e| Fault::net(&e))?;
        let size = self.sftp.metadata(part).await.map_err(failed)?.size;
        if size == Some(file.size) { Ok(()) } else { Err(SPOILED.into()) }
    }

    pub async fn get(&mut self, id: &str, dest: &Path, meter: &Meter) -> Result<(), Fault> {
        let mut src = self.sftp.open(self.at(id)).await.map_err(failed)?;
        let mut dst = tokio::fs::File::create(dest).await.map_err(|e| e.to_string())?;
        meter.pump(&mut src, &mut dst).await
    }

    pub async fn delete(&mut self, id: &str) -> Result<(), Fault> {
        self.sftp.remove_file(self.at(id)).await.map_err(failed)
    }
}
