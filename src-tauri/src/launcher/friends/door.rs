use super::{Friends, Reply, Request, INVALID};
use crate::launcher::world_call;
use iroh::EndpointId;

impl Friends {
    pub(super) async fn gate_reply(&self, id: &str) -> Reply {
        {
            let state = self.state.lock().await;
            if state.book.profile.offline() || !state.book.contacts.contains_key(id) {
                return Reply::No;
            }
        }
        world_call::open_label().map_or(Reply::No, |label| Reply::Gate(world_call::plain_text(&label, world_call::MAX_NAME)))
    }

    pub(super) async fn enter_reply(&self, id: &str, guest: &str) -> Reply {
        let Ok(guest) = guest.parse::<EndpointId>() else { return Reply::No };
        let Some(welcome) = self.welcomes(id).await else { return Reply::No };
        let Some(code) = world_call::entry_for(id, welcome).await else { return Reply::No };
        let state = self.state.lock().await;
        if state.book.profile.offline() || !state.book.contacts.contains_key(id) {
            return Reply::No;
        }
        if state.book.welcome.contains(id) {
            world_call::let_in(id, guest);
        }
        Reply::Door(code)
    }

    pub(super) async fn welcomes(&self, id: &str) -> Option<bool> {
        let state = self.state.lock().await;
        let known = !state.book.profile.offline() && state.book.contacts.contains_key(id);
        known.then(|| state.book.welcome.contains(id))
    }

    async fn friend(&self, id: &str) -> Result<EndpointId, String> {
        if !self.state.lock().await.book.contacts.contains_key(id) {
            return Err(INVALID.into());
        }
        id.parse().map_err(|_| INVALID.into())
    }

    pub(super) async fn set_welcome(&self, id: &str, on: bool) -> Result<(), String> {
        let mut state = self.state.lock().await;
        if state.retired {
            return Err("move.restart".into());
        }
        if !state.book.contacts.contains_key(id) {
            return Err(INVALID.into());
        }
        let mut next = state.book.clone();
        if on {
            next.welcome.insert(id.into());
        } else {
            next.welcome.remove(id);
        }
        self.vault.save(&next)?;
        state.book = next;
        if !on {
            world_call::forget(id);
        }
        Ok(())
    }
}

#[tauri::command]
pub async fn friends_gate(id: String) -> Result<Option<String>, String> {
    let service = Friends::get().await?;
    let friend = service.friend(&id).await?;
    Ok(match service.exchange(friend, Request::Gate).await {
        Ok(Reply::Gate(label)) => Some(world_call::plain_text(&label, world_call::MAX_NAME)),
        _ => None,
    })
}

#[tauri::command]
pub async fn friends_enter(id: String) -> Result<String, String> {
    world_call::allowed()?;
    let service = Friends::get().await?;
    let friend = service.friend(&id).await?;
    if let Some(code) = service.home_door(&friend).await {
        return Ok(code);
    }
    let key = world_call::new_key();
    let request = Request::Enter { guest: key.public().to_string() };
    match service.exchange(friend, request).await? {
        Reply::Door(code) => {
            let code = world_call::checked_code(&code).map_err(|_| "friends.gone")?;
            world_call::keep_pass(&code, key);
            Ok(code)
        }
        _ => Err("friends.gone".into()),
    }
}

#[tauri::command]
pub async fn friends_welcome(id: String, on: bool) -> Result<(), String> {
    Friends::get().await?.set_welcome(&id, on).await
}
