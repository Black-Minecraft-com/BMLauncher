use super::{wire, Book, Friends, State, BASE, WAIT};
use base64::Engine;
use iroh::{
    endpoint::{presets, PortmapperConfig, RecvStream, SendStream},
    Endpoint, EndpointId, SecretKey,
};
use rand::{rngs::OsRng, Rng, RngCore};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, sync::Arc, time::Duration};
use tauri::ipc::Channel;
use tokio::{
    sync::{oneshot, Mutex},
    time::timeout,
};

const PROTOCOL: &[u8] = b"bmlauncher/contacts/move/1";
const EXPIRED: &str = "move.expired";
const FAILED: &str = "move.failed";
const BLOCKED: &str = "move.blocked";
const VERIFY: &str = "move.verify";
const UNCERTAIN: &str = "move.uncertain";
const LIMIT: usize = 1024 * 1024;
static SESSION: Mutex<Option<Session>> = Mutex::const_new(None);

struct Session {
    id: String,
    cancel: Option<oneshot::Sender<()>>,
    approve: Option<oneshot::Sender<Result<String, String>>>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Progress {
    Ticket(String),
    Pin(String),
    Confirm,
    Writing,
}

#[derive(Serialize, Deserialize)]
struct Knock {
    secret: [u8; 16],
    pin: String,
}

#[derive(Serialize, Deserialize)]
struct Contacts {
    key: [u8; 32],
    contacts: BTreeMap<String, String>,
}

struct Ticket {
    address: EndpointId,
    secret: [u8; 16],
}

impl Ticket {
    fn new(address: EndpointId) -> Self {
        let mut secret = [0; 16];
        OsRng.fill_bytes(&mut secret);
        Self { address, secret }
    }

    fn text(&self) -> String {
        let mut data = self.address.as_bytes().to_vec();
        data.extend_from_slice(&self.secret);
        format!("BM-MOVE-{}", BASE.encode(data))
    }

    fn parse(text: &str) -> Result<Self, String> {
        let code = text
            .trim()
            .strip_prefix("BM-MOVE-")
            .filter(|s| s.len() == 64)
            .ok_or("move.invalid")?;
        let data = BASE.decode(code).map_err(|_| "move.invalid")?;
        let address = EndpointId::from_bytes(data[..32].try_into().map_err(|_| FAILED)?)
            .map_err(|_| "move.invalid")?;
        Ok(Self {
            address,
            secret: data[32..].try_into().map_err(|_| FAILED)?,
        })
    }
}

impl State {
    fn transferable(&self, sending: bool) -> Result<(), String> {
        if self.retired {
            return Err("move.restart".into());
        }
        if self.pending.is_some() || self.call.is_some() || self.invitation.is_some() {
            return Err("move.busy".into());
        }
        if self.book.contacts.is_empty() == sending {
            return Err(if sending { "move.empty" } else { "move.exists" }.into());
        }
        Ok(())
    }

    fn install(&mut self, vault: &super::Vault, data: Contacts) -> Result<(), String> {
        if self.retired {
            return Err("move.restart".into());
        }
        let next = Book {
            key: data.key,
            contacts: data.contacts,
            profile: self.book.profile.clone(),
            welcome: Default::default(),
        };
        vault.save(&next)?;
        self.book = next;
        self.retired = true;
        self.offers.clear();
        Ok(())
    }
}

struct Transfer {
    id: String,
    service: Arc<Friends>,
    events: Channel<Progress>,
}

impl Transfer {
    fn allowed() -> Result<(), String> {
        if !crate::launcher::kid_guard::transfer_allowed() {
            return Err(BLOCKED.into());
        }
        Ok(())
    }

    async fn commit(&self) -> Result<(), String> {
        Self::allowed()?;
        let mut active = SESSION.lock().await;
        let session = active.as_mut().filter(|s| s.id == self.id).ok_or(EXPIRED)?;
        self.events.send(Progress::Writing).map_err(|_| EXPIRED)?;
        session.cancel.take().ok_or(EXPIRED)?.send(()).ok();
        Ok(())
    }

    async fn send(&self) -> Result<(), String> {
        let endpoint = Endpoint::builder(presets::N0)
            .alpns(vec![PROTOCOL.to_vec()])
            .clear_ip_transports()
            .portmapper_config(PortmapperConfig::Disabled)
            .bind()
            .await
            .map_err(|_| FAILED)?;
        timeout(WAIT, endpoint.online()).await.map_err(|_| FAILED)?;
        let ticket = Ticket::new(endpoint.id());
        self.events
            .send(Progress::Ticket(ticket.text()))
            .map_err(|_| EXPIRED)?;
        let (connection, mut tx, mut rx, pin) = loop {
            let incoming = endpoint.accept().await.ok_or(EXPIRED)?;
            let Ok(Ok(connection)) = timeout(WAIT, incoming).await else {
                continue;
            };
            let Ok(Ok((tx, mut rx))) = timeout(WAIT, connection.accept_bi()).await else {
                continue;
            };
            let Ok(Ok(knock)) = timeout(WAIT, wire::receive::<Knock>(&mut rx, 200)).await else {
                continue;
            };
            if knock.secret == ticket.secret
                && knock.pin.len() == 8
                && knock.pin.bytes().all(|c| c.is_ascii_digit())
            {
                break (connection, tx, rx, knock.pin);
            }
        };
        let (approve, approval) = oneshot::channel();
        {
            let mut active = SESSION.lock().await;
            active
                .as_mut()
                .filter(|s| s.id == self.id)
                .ok_or(EXPIRED)?
                .approve = Some(approve);
        }
        self.events.send(Progress::Confirm).map_err(|_| EXPIRED)?;
        let supplied = tokio::select! {
            _ = connection.closed() => return Err(EXPIRED.into()),
            _ = rx.read_to_end(0) => return Err(EXPIRED.into()),
            result = approval => result.map_err(|_| EXPIRED)??,
        };
        if supplied != pin {
            return Err("move.wrong".into());
        }
        let mut state = self.service.state.lock().await;
        state.expire();
        state.transferable(true)?;
        let data = Contacts {
            key: state.book.key,
            contacts: state.book.contacts.clone(),
        };
        if serde_json::to_vec(&data).map_err(|_| FAILED)?.len() > LIMIT {
            return Err(FAILED.into());
        }
        self.commit().await?;
        timeout(WAIT, Self::deliver(&mut tx, &mut rx, &data))
            .await
            .map_err(|_| UNCERTAIN)??;
        let mut key = [0; 32];
        OsRng.fill_bytes(&mut key);
        state
            .install(
                &self.service.vault,
                Contacts {
                    key,
                    contacts: BTreeMap::new(),
                },
            )
            .map_err(|_| UNCERTAIN)?;
        drop(state);
        self.service.endpoint.close().await;
        Ok(())
    }

    async fn deliver(
        tx: &mut SendStream,
        rx: &mut RecvStream,
        data: &Contacts,
    ) -> Result<(), String> {
        wire::send(tx, data).await.map_err(|_| UNCERTAIN)?;
        let saved: bool = wire::receive(rx, 16).await.map_err(|_| UNCERTAIN)?;
        if !saved {
            return Err(FAILED.into());
        }
        let _ = tx.finish();
        Ok(())
    }

    async fn receive(&self, text: &str) -> Result<(), String> {
        let ticket = Ticket::parse(text)?;
        let connection = timeout(
            WAIT,
            self.service.endpoint.connect(ticket.address, PROTOCOL),
        )
        .await
        .map_err(|_| FAILED)?
        .map_err(|_| FAILED)?;
        let (mut tx, mut rx) = connection.open_bi().await.map_err(|_| FAILED)?;
        let pin = format!("{:08}", OsRng.gen_range(0..100_000_000u32));
        wire::send(
            &mut tx,
            &Knock {
                secret: ticket.secret,
                pin: pin.clone(),
            },
        )
        .await
        .map_err(|_| FAILED)?;
        self.events.send(Progress::Pin(pin)).map_err(|_| EXPIRED)?;
        let data: Contacts = wire::receive(&mut rx, LIMIT).await.map_err(|_| EXPIRED)?;
        let id = SecretKey::from_bytes(&data.key).public();
        if data.contacts.is_empty()
            || id == self.service.endpoint.id()
            || data.contacts.iter().any(|(key, name)| {
                !super::valid(name)
                    || key
                        .parse::<EndpointId>()
                        .map_or(true, |peer| peer == id || peer.to_string() != *key)
            })
        {
            return Err(FAILED.into());
        }
        let mut state = self.service.state.lock().await;
        state.expire();
        state.transferable(false)?;
        self.commit().await?;
        state.install(&self.service.vault, data)?;
        drop(state);
        let sent = wire::send(&mut tx, &true).await.is_ok() && tx.finish().is_ok();
        let acknowledged = sent && matches!(timeout(WAIT, tx.stopped()).await, Ok(Ok(None)));
        self.service.endpoint.close().await;
        if !acknowledged {
            return Err(UNCERTAIN.into());
        }
        Ok(())
    }
}

#[tauri::command]
pub async fn move_begin(
    window: tauri::WebviewWindow,
    id: String,
    ticket: Option<String>,
    events: Channel<Progress>,
) -> Result<(), String> {
    if window.label() != "main" {
        return Err(BLOCKED.into());
    }
    Transfer::allowed()?;
    let service = Friends::get().await?.clone();
    {
        let mut state = service.state.lock().await;
        state.expire();
        state.transferable(ticket.is_none())?;
    }
    let (cancel, cancelled) = oneshot::channel();
    {
        let mut active = SESSION.lock().await;
        if active.is_some() {
            return Err("move.busy".into());
        }
        *active = Some(Session {
            id: id.clone(),
            cancel: Some(cancel),
            approve: None,
        });
    }
    let transfer = Transfer {
        id,
        service,
        events,
    };
    let work = async {
        match ticket {
            Some(code) => transfer.receive(&code).await,
            None => transfer.send().await,
        }
    };
    tokio::pin!(work);
    let result = tokio::select! {
        result = &mut work => result,
        signal = cancelled => if signal.is_ok() { work.await } else { Err(EXPIRED.into()) },
        _ = tokio::time::sleep(Duration::from_secs(300)) => {
            let committed = SESSION.lock().await.as_ref().is_some_and(|s| s.cancel.is_none());
            if committed { work.await } else { Err(EXPIRED.into()) }
        }
    };
    let mut active = SESSION.lock().await;
    if active.as_ref().is_some_and(|s| s.id == transfer.id) {
        *active = None;
    }
    result
}

#[tauri::command]
pub async fn move_cancel(id: String) {
    let mut active = SESSION.lock().await;
    if active
        .as_ref()
        .is_some_and(|s| s.id == id && s.cancel.is_some())
    {
        *active = None;
    }
}

#[tauri::command]
pub async fn move_approve(
    window: tauri::WebviewWindow,
    id: String,
    pin: String,
) -> Result<(), String> {
    if window.label() != "main" {
        return Err(BLOCKED.into());
    }
    Transfer::allowed()?;
    let approve = SESSION
        .lock()
        .await
        .as_mut()
        .filter(|s| s.id == id)
        .and_then(|s| s.approve.take())
        .ok_or(EXPIRED)?;
    let result = verify(window).await.map(|_| pin);
    approve.send(result).map_err(|_| EXPIRED.into())
}

#[cfg(windows)]
async fn verify(window: tauri::WebviewWindow) -> Result<(), String> {
    use windows::Security::Credentials::UI::{UserConsentVerificationResult, UserConsentVerifier};
    use windows::Win32::System::WinRT::IUserConsentVerifierInterop;
    use windows_future::IAsyncOperation;
    let (send, receive) = oneshot::channel();
    let main = window.clone();
    window
        .run_on_main_thread(move || {
            let result = (|| {
                let hwnd = main.hwnd().ok()?;
                let verifier =
                    windows_core::factory::<UserConsentVerifier, IUserConsentVerifierInterop>()
                        .ok()?;
                let operation: IAsyncOperation<UserConsentVerificationResult> = unsafe {
                    verifier
                        .RequestVerificationForWindowAsync(
                            hwnd,
                            &windows_core::HSTRING::from(
                                "BM Launcher — перенести список друзей на другой компьютер",
                            ),
                        )
                        .ok()?
                };
                Some(operation)
            })();
            let _ = send.send(result);
        })
        .map_err(|_| VERIFY)?;
    let operation = receive.await.map_err(|_| VERIFY)?.ok_or(VERIFY)?;
    if operation.await.map_err(|_| VERIFY)? != UserConsentVerificationResult::Verified {
        return Err(VERIFY.into());
    }
    Ok(())
}

#[cfg(target_os = "macos")]
async fn verify(_: tauri::WebviewWindow) -> Result<(), String> {
    extern "C" {
        fn bm_confirm_transfer() -> std::os::raw::c_int;
    }
    let confirmed = tokio::task::spawn_blocking(|| unsafe { bm_confirm_transfer() })
        .await
        .map_err(|_| VERIFY)?;
    if confirmed == 1 {
        Ok(())
    } else {
        Err(VERIFY.into())
    }
}

#[cfg(any(target_os = "linux", test))]
struct LinuxOwner;

#[cfg(any(target_os = "linux", test))]
impl LinuxOwner {
    fn subject(stat: &str, pid: u32, uid: u32) -> Result<String, String> {
        let (_, fields) = stat.rsplit_once(')').ok_or(VERIFY)?;
        let start = fields
            .split_whitespace()
            .nth(19)
            .and_then(|value| value.parse::<u64>().ok())
            .ok_or(VERIFY)?;
        Ok(format!("{pid},{start},{uid}"))
    }
}

#[cfg(target_os = "linux")]
async fn verify(_: tauri::WebviewWindow) -> Result<(), String> {
    let stat = std::fs::read_to_string("/proc/self/stat").map_err(|_| VERIFY)?;
    let subject = LinuxOwner::subject(&stat, std::process::id(), unsafe { libc::getuid() })?;
    let action = "wtf.bm.launcher.transfer";
    let policy = format!("/usr/share/polkit-1/actions/{action}.policy");
    if !std::path::Path::new(&policy).is_file() {
        return Err("move.polkit".into());
    }
    let mut command = tokio::process::Command::new("/usr/bin/pkcheck");
    command
        .args([
            "--action-id",
            action,
            "--process",
            &subject,
            "--allow-user-interaction",
        ])
        .kill_on_drop(true);
    let status = timeout(Duration::from_secs(90), command.status())
        .await
        .map_err(|_| VERIFY)?
        .map_err(|_| "move.polkit")?;
    if status.success() {
        Ok(())
    } else {
        Err(VERIFY.into())
    }
}

#[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
async fn verify(_: tauri::WebviewWindow) -> Result<(), String> {
    Err(VERIFY.into())
}

#[cfg(test)]
mod tests {
    use super::super::{tests::local, Vault};
    use super::*;

    #[test]
    fn linux_permission_subject_includes_process_start_and_uid() {
        let stat =
            "42 (BM Launcher) helper) S 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 123456 20";
        assert_eq!(
            LinuxOwner::subject(stat, 42, 1000).unwrap(),
            "42,123456,1000"
        );
        assert!(LinuxOwner::subject("42 (short) S", 42, 1000).is_err());
    }

    #[test]
    fn separate_pairing_codes() {
        let address = SecretKey::from_bytes(&[4; 32]).public();
        let ticket = Ticket::new(address);
        let parsed = Ticket::parse(&ticket.text()).unwrap();
        assert_eq!(parsed.address, address);
        assert_eq!(parsed.secret, ticket.secret);
        assert!(super::super::decode(&ticket.text()).is_err());
        assert!(Ticket::parse("BM-MOVE-123").is_err());
        assert!(Ticket::parse(&ticket.text()[8..]).is_err());
    }

    #[tokio::test]
    async fn storage_failure_keeps_original_and_success_preserves_destination_profile() {
        let source = local().await;
        let destination = local().await;
        let friend = SecretKey::from_bytes(&[6; 32]).public().to_string();
        let mut old = source.state.lock().await;
        let mut new = destination.state.lock().await;
        assert!(old.transferable(true).is_err());
        old.update(&source.vault, friend.clone(), Some("Alex".into()))
            .unwrap();
        old.book.profile.note = "source".into();
        new.book.profile.note = "destination".into();
        assert!(old.transferable(false).is_err());
        assert!(new.transferable(false).is_ok());
        let data = || Contacts {
            key: old.book.key,
            contacts: old.book.contacts.clone(),
        };
        let invalid = Vault(source.vault.0.join("not-a-directory"));
        assert!(new.install(&invalid, data()).is_err());
        assert!(!new.retired);
        assert_eq!(source.vault.load().unwrap().contacts[&friend], "Alex");
        new.install(&destination.vault, data()).unwrap();
        assert!(new.retired);
        let saved = destination.vault.load().unwrap();
        assert_eq!(saved.key, old.book.key);
        assert_eq!(saved.contacts[&friend], "Alex");
        assert_eq!(saved.profile.note, "destination");
        assert!(new.transferable(false).is_err());
        drop(old);
        drop(new);
        std::fs::remove_file(&source.vault.0).unwrap();
        std::fs::remove_file(&destination.vault.0).unwrap();
        source.endpoint.close().await;
        destination.endpoint.close().await;
    }

    #[tokio::test]
    async fn cancellation_is_bound_to_session() {
        let (cancel, cancelled) = oneshot::channel();
        *SESSION.lock().await = Some(Session {
            id: "current".into(),
            cancel: Some(cancel),
            approve: None,
        });
        move_cancel("other".into()).await;
        assert!(SESSION.lock().await.is_some());
        move_cancel("current".into()).await;
        assert!(cancelled.await.is_err());
        assert!(SESSION.lock().await.is_none());
    }
}
