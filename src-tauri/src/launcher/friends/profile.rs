use super::{Book, Friends, Reply, Request, INVALID, UNAVAILABLE};
use iroh::EndpointId;
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicBool, Ordering};

static QUIET: AtomicBool = AtomicBool::new(false);

#[derive(Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(super) enum Presence {
    #[default]
    Online,
    Quiet,
    Offline,
}

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Profile {
    pub(super) presence: Presence,
    pub(super) note: String,
    avatar: String,
    theme: u8,
    pub(super) version: String,
}

impl Profile {
    pub(super) fn offline(&self) -> bool {
        self.presence == Presence::Offline
    }

    pub(super) fn closed(&self) -> bool {
        self.presence != Presence::Online
    }

    pub(super) fn apply(&self) {
        QUIET.store(self.presence == Presence::Quiet, Ordering::Relaxed);
    }

    fn valid(&self) -> bool {
        let photo = self.avatar.strip_prefix("data:image/jpeg;base64,");
        self.theme <= 5
            && self.note.chars().count() <= 60
            && !self.note.chars().any(|c| {
                c.is_control() || matches!(c, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
            })
            && self.version.len() <= 32
            && self.version.bytes().all(|c| c.is_ascii_hexdigit())
            && (self.avatar.is_empty()
                || photo.is_some_and(|s| {
                    s.len() <= 24000
                        && s.starts_with("/9j/")
                        && s.bytes()
                            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'+' | b'/' | b'='))
                }))
    }
}

pub(crate) fn quiet() -> bool {
    QUIET.load(Ordering::Relaxed)
}

impl Friends {
    pub(super) async fn profile_reply(&self, id: &str, version: &str) -> Reply {
        let state = self.state.lock().await;
        let book = &state.book;
        if !book.contacts.contains_key(id) || book.profile.offline() {
            return Reply::No;
        }
        if !version.is_empty() && version == book.profile.version {
            return Reply::Unchanged;
        }
        Reply::Profile(book.profile.clone())
    }
}

#[tauri::command]
pub async fn friends_profile() -> Result<Profile, String> {
    Ok(Friends::get()
        .await?
        .state
        .lock()
        .await
        .book
        .profile
        .clone())
}

#[tauri::command]
pub async fn friends_profile_save(mut profile: Profile) -> Result<Profile, String> {
    profile.version = format!("{:032x}", rand::random::<u128>());
    if !profile.valid() {
        return Err("profile.invalid".into());
    }
    let service = Friends::get().await?;
    let mut state = service.state.lock().await;
    if state.retired {
        return Err("move.restart".into());
    }
    let next = Book {
        profile: profile.clone(),
        ..state.book.clone()
    };
    service.vault.save(&next)?;
    state.book = next;
    profile.apply();
    if profile.offline() {
        state.offers.clear();
    }
    if profile.closed() {
        if state
            .call
            .as_ref()
            .and_then(super::voice::Slot::ringing)
            .is_some()
        {
            state.call = None;
        }
    }
    Ok(profile)
}

#[tauri::command]
pub async fn friends_profile_read(id: String, version: String) -> Result<Option<Profile>, String> {
    let service = Friends::get().await?;
    if version.len() > 32 || !service.state.lock().await.book.contacts.contains_key(&id) {
        return Err(INVALID.into());
    }
    let peer = id.parse::<EndpointId>().map_err(|_| INVALID)?;
    let result = service
        .exchange(peer, Request::Profile(version.clone()))
        .await;
    if !service.state.lock().await.book.contacts.contains_key(&id) {
        return Err(INVALID.into());
    }
    match result {
        Ok(Reply::Profile(profile)) if profile.valid() && !profile.offline() => Ok(Some(profile)),
        Ok(Reply::Unchanged) if !version.is_empty() => Ok(None),
        _ => Err(UNAVAILABLE.into()),
    }
}
