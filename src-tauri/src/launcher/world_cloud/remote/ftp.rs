use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use suppaftp::tokio::{AsyncRustlsConnector, AsyncRustlsFtpStream};
use suppaftp::types::FileType;
use suppaftp::{FtpError, Mode, Status};
use tokio_rustls::TlsConnector;

use super::super::config::{Kind, Storage};
use super::super::naming::CopyName;
use super::super::secrets::Secret;
use super::super::tls::Trust;
use super::super::transfer::{LocalFile, Meter};
use super::{connect_tcp, segments, Fault, RemoteFile, DENIED, FULL, GONE, PART, SPOILED, UNREACHABLE};

pub struct Ftp {
    ftp: AsyncRustlsFtpStream,
}

fn failed(e: FtpError) -> Fault {
    match e {
        FtpError::UnexpectedResponse(r) => match r.status {
            Status::NotLoggedIn => DENIED.into(),
            Status::FileUnavailable => GONE.into(),
            Status::ExceededStorage => FULL.into(),
            s => Fault::Text(format!("Хранилище ответило ошибкой {}", s.code())),
        },
        FtpError::ConnectionError(e) => Fault::net(&e),
        e => Fault::Text(format!("Связь с хранилищем оборвалась: {e}")),
    }
}

impl Ftp {
    pub async fn open(storage: &Storage, secret: &Secret) -> Result<Self, Fault> {
        tokio::time::timeout(Duration::from_secs(45), Self::dial(storage, secret)).await.unwrap_or_else(|_| Err(UNREACHABLE.into()))
    }

    async fn dial(storage: &Storage, secret: &Secret) -> Result<Self, Fault> {
        let host = storage.host.trim().trim_start_matches('[').trim_end_matches(']').to_string();
        let tcp = connect_tcp(&host, storage.port_or_default()).await?;
        let v6 = tcp.peer_addr().is_ok_and(|a| a.is_ipv6());
        let mut ftp = if storage.kind == Kind::Ftps {
            let trust = Trust::new(storage.pin.as_deref())?;
            let connector = AsyncRustlsConnector::from(TlsConnector::from(Arc::new(trust.config.clone())));
            let secured = if storage.implicit_tls {
                AsyncRustlsFtpStream::connect_secure_implicit_with_stream(tcp, connector, &host).await
            } else {
                AsyncRustlsFtpStream::connect_with_stream(tcp).await.map_err(failed)?.into_secure(connector, &host).await
            };
            secured.map_err(|e| trust.explain(failed(e)))?
        } else {
            AsyncRustlsFtpStream::connect_with_stream(tcp).await.map_err(failed)?
        };
        if v6 {
            ftp.set_mode(Mode::ExtendedPassive);
        } else {
            ftp.set_passive_nat_workaround(true);
        }
        ftp.login(storage.user.trim(), &secret.password).await.map_err(|e| match e {
            FtpError::UnexpectedResponse(_) => DENIED.into(),
            e => failed(e),
        })?;
        if storage.kind == Kind::Ftps && storage.implicit_tls {
            for line in ["PBSZ 0", "PROT P"] {
                ftp.custom_command(line, &[Status::CommandOk]).await.map_err(failed)?;
            }
        }
        ftp.transfer_type(FileType::Binary).await.map_err(failed)?;
        if storage.path.trim().starts_with('/') {
            ftp.cwd("/").await.map_err(failed)?;
        }
        for part in segments(&storage.path)? {
            if ftp.cwd(&part).await.is_err() {
                let denied = |_| Fault::from("Сервер не разрешает писать в эту папку");
                ftp.mkdir(&part).await.map_err(denied)?;
                ftp.cwd(&part).await.map_err(denied)?;
            }
        }
        Ok(Self { ftp })
    }

    pub async fn list(&mut self) -> Result<Vec<RemoteFile>, Fault> {
        let names = match self.ftp.nlst(None).await {
            Ok(n) => n,
            Err(FtpError::UnexpectedResponse(r)) if matches!(r.status, Status::FileUnavailable | Status::RequestFileActionIgnored) => Vec::new(),
            Err(e) => return Err(failed(e)),
        };
        let mut out = Vec::new();
        for raw in names {
            let name = raw.trim().rsplit(['/', '\\']).next().unwrap_or("").to_string();
            let ours = name.strip_suffix(PART).unwrap_or(&name);
            if CopyName::parse(ours).is_some() {
                let size = self.ftp.size(&name).await.map(|s| s as u64).unwrap_or(0);
                out.push(RemoteFile { id: name.clone(), name, size });
            }
        }
        Ok(out)
    }

    pub async fn put(&mut self, name: &str, file: &LocalFile, meter: &Meter) -> Result<(), Fault> {
        let part = format!("{name}{PART}");
        let sent = self.write(&part, file, meter).await;
        if sent.is_err() {
            let _ = tokio::time::timeout(Duration::from_secs(10), self.ftp.rm(&part)).await;
            return sent;
        }
        self.ftp.rename(part.as_str(), name).await.map_err(failed)
    }

    async fn write(&mut self, part: &str, file: &LocalFile, meter: &Meter) -> Result<(), Fault> {
        let mut src = tokio::fs::File::open(&file.path).await.map_err(|e| e.to_string())?;
        let mut dst = self.ftp.put_with_stream(part).await.map_err(failed)?;
        meter.pump(&mut src, &mut dst).await?;
        dst.finish().await.map_err(failed)?;
        let size = self.ftp.size(part).await.map_err(failed)? as u64;
        if size == file.size { Ok(()) } else { Err(SPOILED.into()) }
    }

    pub async fn get(&mut self, id: &str, dest: &Path, meter: &Meter) -> Result<(), Fault> {
        let mut src = self.ftp.retr_as_stream(id).await.map_err(failed)?;
        let mut dst = tokio::fs::File::create(dest).await.map_err(|e| e.to_string())?;
        meter.pump(&mut src, &mut dst).await?;
        src.finish().await.map_err(failed)
    }

    pub async fn delete(&mut self, id: &str) -> Result<(), Fault> {
        self.ftp.rm(id).await.map_err(failed)
    }
}
