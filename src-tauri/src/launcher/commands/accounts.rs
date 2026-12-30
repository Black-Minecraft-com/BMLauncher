use crate::launcher::account_store;
use crate::launcher::ely;
use crate::launcher::home;
use crate::launcher::msa;
use crate::launcher::pulse;

#[tauri::command]
pub fn accounts_list() -> Vec<msa::AccountDto> {
    msa::accounts()
}

#[tauri::command]
pub async fn accounts_login(page: Option<msa::AuthPageText>) -> Result<msa::AccountDto, String> {
    let account = msa::login(page.unwrap_or_default()).await?;
    let mut home = home::load_home()?;
    home.selected_account = Some(account.uuid.clone());
    home::save_home(&home)?;
    pulse::step(pulse::Step::Account);
    Ok(account)
}

#[tauri::command]
pub async fn accounts_login_code(app: tauri::AppHandle) -> Result<msa::AccountDto, String> {
    let account = msa::by_code::login(|ticket| {
        let _ = tauri::Emitter::emit(&app, "account-code", ticket);
    })
    .await?;
    let mut home = home::load_home()?;
    home.selected_account = Some(account.uuid.clone());
    home::save_home(&home)?;
    pulse::step(pulse::Step::Account);
    Ok(account)
}

#[tauri::command]
pub async fn accounts_ely_login(
    username: String,
    password: String,
    totp: Option<String>,
) -> Result<ely::ElyAccount, String> {
    if option_env!("BLAU_NO_OFFLINE").is_some() {
        return Err("Вход через Ely.by в этой сборке выключен.".into());
    }
    let account = ely::login(&username, &password, totp.as_deref()).await?;
    let mut home = home::load_home()?;
    home.selected_account = Some(account.uuid.clone());
    home::save_home(&home)?;
    pulse::step(pulse::Step::Account);
    Ok(account)
}

#[tauri::command]
pub fn curseforge_key_state() -> crate::launcher::curseforge::KeyState {
    crate::launcher::curseforge::state()
}

#[tauri::command]
pub async fn curseforge_key_set(value: String) -> Result<crate::launcher::curseforge::KeyState, String> {
    crate::launcher::curseforge::set_key(value).await
}

#[tauri::command]
pub fn accounts_msa_client_id() -> msa::ClientIdState {
    msa::client_id_state()
}

#[tauri::command]
pub fn accounts_msa_client_id_set(value: String) -> Result<msa::ClientIdState, String> {
    msa::set_client_id(&value)
}

#[tauri::command]
pub fn accounts_login_cancel() {
    msa::cancel_login();
}

#[tauri::command]
pub async fn accounts_remove(uuid: String) -> Result<(), String> {
    if let Some(stored) = account_store::get(uuid.trim()).filter(|a| a.is_ely()) {
        ely::signout(&stored).await;
    }
    msa::remove(uuid.trim())?;
    let mut home = home::load_home()?;
    if home.selected_account.as_deref() == Some(uuid.trim()) {
        home.selected_account = None;
        home::save_home(&home)?;
    }
    Ok(())
}
