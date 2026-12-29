use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};

use base64::{engine::general_purpose::STANDARD, Engine};
use rand::RngCore;
use ring::signature::{RsaKeyPair, RSA_PKCS1_SHA256};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::launcher::cosmetics::{Owner, SLOTS};
use crate::launcher::net::{self, Service};
use crate::launcher::vanilla_launch::LaunchAuth;
use crate::launcher::pseudo_skin::{self, SharedSkin};
use crate::launcher::{cosmetics, launcher_log, offline_uuid, paths, skins};

const WEARERS_URL: &str = "https://playbm.app/api/wearers";
const SKINS_URL: &str = "https://playbm.app/api/skins";
const MOJANG_CERTIFICATE: &str = "https://api.minecraftservices.com/player/certificates";
const MOJANG_PROFILE: &str = "https://sessionserver.mojang.com/session/minecraft/profile";
const ELY_JOIN: &str = "https://authserver.ely.by/api/authlib-injector/sessionserver/session/minecraft/join";
const LOOK_EVERY: Duration = Duration::from_secs(10);
const RETRY_AFTER: Duration = Duration::from_secs(600);
const RENEW_SECS: i64 = 3 * 86_400;
const SKIN_TRIES: u32 = 4;
const SKIN_PAUSE: Duration = Duration::from_secs(60);

type Items = BTreeMap<String, String>;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Kind {
    Offline,
    Microsoft,
    Ely,
}

#[derive(Clone)]
struct Player {
    owner: Owner,
    kind: Kind,
    id: String,
    name: String,
    token: String,
    unplugged: bool,
    licence: Option<Box<Player>>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct SentSkin {
    hash: String,
    slim: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Sent {
    items: Items,
    at: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    skin: Option<SentSkin>,
    #[serde(default)]
    bm: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    cape: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Default)]
struct Look {
    items: Items,
    skin: Option<SharedSkin>,
    bm: bool,
    cape: Option<String>,
}

impl Look {
    fn of(player: &Player) -> Self {
        let skin = match player.kind {
            Kind::Offline => pseudo_skin::shared(&player.owner),
            Kind::Ely => pseudo_skin::shared_chosen(&player.owner),
            Kind::Microsoft => None,
        };
        let bm = !crate::launcher::home::load_home().map(|h| h.hide_bm_badge).unwrap_or(false);
        Self { items: cosmetics::shown(&player.owner), skin, bm, cape: cosmetics::cape(&player.owner) }
    }

    fn skin_mark(&self) -> Option<SentSkin> {
        self.skin.as_ref().map(|skin| SentSkin { hash: skin.hash.clone(), slim: skin.slim })
    }

    fn empty(&self) -> bool {
        self.items.is_empty() && self.skin.is_none() && !self.bm && self.cape.is_none()
    }
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
struct Memo {
    key: String,
    sent: BTreeMap<String, Sent>,
}

static PLAYERS: Mutex<Vec<Player>> = Mutex::new(Vec::new());
static WATCHING: AtomicBool = AtomicBool::new(false);

fn players() -> MutexGuard<'static, Vec<Player>> {
    PLAYERS.lock().unwrap_or_else(|e| e.into_inner())
}

fn random_hex<const BYTES: usize>() -> String {
    let mut bytes = [0u8; BYTES];
    rand::thread_rng().fill_bytes(&mut bytes);
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn memo_path() -> Result<PathBuf, String> {
    Ok(paths::launcher_settings_dir()?.join("wearers.json"))
}

fn read_memo() -> Memo {
    memo_path()
        .ok()
        .and_then(|file| std::fs::read_to_string(file).ok())
        .and_then(|raw| serde_json::from_str(&raw).ok())
        .unwrap_or_default()
}

fn save_memo(memo: &Memo) -> Result<(), String> {
    let text = serde_json::to_string_pretty(memo).map_err(|e| e.to_string())?;
    cosmetics::write_atomic(&memo_path()?, text.as_bytes())
}

fn stale(sent: Option<&Sent>, look: &Look, now: i64) -> bool {
    match sent {
        None => !look.empty(),
        Some(sent) => sent.items != look.items || sent.skin != look.skin_mark() || sent.bm != look.bm || sent.cape != look.cape || (!look.empty() && now - sent.at > RENEW_SECS),
    }
}

fn pem_body(pem: &str) -> String {
    pem.lines().map(str::trim).filter(|line| !line.starts_with("-----")).collect()
}

fn sign(private_pem: &str, message: &[u8]) -> Result<String, String> {
    let der = STANDARD.decode(pem_body(private_pem)).map_err(|e| e.to_string())?;
    let pair = RsaKeyPair::from_pkcs8(&der).map_err(|e| e.to_string())?;
    let mut seal = vec![0u8; pair.public().modulus_len()];
    pair.sign(&RSA_PKCS1_SHA256, &ring::rand::SystemRandom::new(), message, &mut seal).map_err(|e| e.to_string())?;
    Ok(STANDARD.encode(seal))
}

fn signed_profile(profile: &Value) -> Result<Value, String> {
    let sealed = profile["properties"]
        .as_array()
        .and_then(|all| all.iter().find(|one| one["name"] == "textures"))
        .filter(|one| one["value"].is_string() && one["signature"].is_string())
        .ok_or("Mojang не подписал профиль игрока")?;
    Ok(json!({ "value": sealed["value"], "signature": sealed["signature"] }))
}

fn licensed_claim(id: &str, certificate: &Value, key: &str, items: &Items) -> Result<Value, String> {
    let text = |path: &str| certificate.pointer(path).and_then(Value::as_str).ok_or_else(|| format!("в сертификате Mojang нет {path}"));
    let expires = chrono::DateTime::parse_from_rfc3339(text("/expiresAt")?).map_err(|e| e.to_string())?.timestamp_millis();
    let worn = SLOTS.iter().filter_map(|slot| items.get(*slot).map(|item| format!("\n{slot}={item}"))).collect::<String>();
    let message = format!("playbm wearers\n{id}\n{key}{worn}");
    Ok(json!({
        "kind": "msa",
        "player": id,
        "key": key,
        "items": items,
        "certificate": {
            "publicKey": pem_body(text("/keyPair/publicKey")?),
            "expiresAt": expires,
            "signature": pem_body(text("/publicKeySignatureV2")?),
        },
        "signature": sign(text("/keyPair/privateKey")?, message.as_bytes())?,
    }))
}

fn with_skin(mut claim: Value, skin: Option<&SentSkin>) -> Value {
    if let Some(skin) = skin {
        claim["skin"] = json!({ "hash": skin.hash, "slim": skin.slim });
    }
    claim
}

fn ely_claim(name: &str, proof: &str, key: &str, items: &Items, skin: Option<&SentSkin>) -> Value {
    with_skin(json!({ "kind": "ely", "name": name, "proof": proof, "key": key, "items": items }), skin)
}

impl Player {
    fn of(auth: &LaunchAuth) -> Vec<Self> {
        let Ok(owner) = Owner::of_auth(auth) else {
            return Vec::new();
        };
        let offline = Self { owner: owner.clone(), kind: Kind::Offline, id: offline_uuid::offline_player_uuid(&auth.name).replace('-', ""), name: auth.name.clone(), token: String::new(), unplugged: auth.unplugged, licence: None };
        let Some(uuid) = &auth.uuid else {
            return vec![offline];
        };
        let kind = if auth.ely { Kind::Ely } else { Kind::Microsoft };
        let licensed = Self { owner, kind, id: uuid.replace('-', ""), name: auth.name.clone(), token: auth.token.clone(), unplugged: auth.unplugged, licence: None };
        let offline = Self { licence: Some(Box::new(licensed.clone())), ..offline };
        vec![licensed, offline]
    }

    fn follow_skin(&self) -> Result<(), String> {
        if self.kind == Kind::Offline {
            return Ok(());
        }
        cosmetics::lend_account_skin(&self.owner, &self.id, &self.name, self.kind == Kind::Ely, None).map(|_| ())
    }

    async fn renew_skin(self) {
        for attempt in 1..=SKIN_TRIES {
            match skins::renew_skin(&self.id, &self.name, self.kind == Kind::Ely, &self.token).await {
                Ok(()) => return,
                Err(e) if attempt == SKIN_TRIES => launcher_log::append_line(&format!("Скин: не узнал свежий скин аккаунта, остаётся прежний — {e}")),
                Err(_) => tokio::time::sleep(SKIN_PAUSE).await,
            }
        }
    }

    async fn claim(&self, key: &str, items: &Items, skin: Option<&SentSkin>, bm: bool) -> Result<Value, String> {
        let mut claim = self.bare_claim(key, items, skin).await?;
        if bm {
            claim["bm"] = json!(true);
        }
        Ok(claim)
    }

    async fn bare_claim(&self, key: &str, items: &Items, skin: Option<&SentSkin>) -> Result<Value, String> {
        match self.kind {
            Kind::Offline => Ok(with_skin(json!({ "kind": "offline", "player": self.id, "key": key, "items": items }), skin)),
            Kind::Microsoft => {
                let reply = http(Service::Microsoft)?.post(MOJANG_CERTIFICATE).bearer_auth(&self.token).json(&json!({})).send().await.map_err(|e| e.to_string())?;
                if !reply.status().is_success() {
                    return Err(format!("Mojang не выдал сертификат игрока: {}", reply.status()));
                }
                licensed_claim(&self.id, &reply.json().await.map_err(|e| e.to_string())?, key, items)
            }
            Kind::Ely => {
                let proof = format!("bm{}", random_hex::<16>());
                let body = json!({ "accessToken": self.token, "selectedProfile": self.id, "serverId": proof });
                let reply = http(Service::Ely)?.post(ELY_JOIN).json(&body).send().await.map_err(|e| e.to_string())?;
                if !reply.status().is_success() {
                    return Err(format!("Ely.by не подтвердил вход: {}", reply.status()));
                }
                Ok(ely_claim(&self.name, &proof, key, items, skin))
            }
        }
    }

    async fn ownership(&self, key: &str, items: &Items) -> Result<Value, String> {
        let mut proof = self.bare_claim(key, items, None).await?;
        if self.kind == Kind::Microsoft {
            let reply = http(Service::Microsoft)?.get(format!("{MOJANG_PROFILE}/{}?unsigned=false", self.id)).send().await.map_err(|e| e.to_string())?;
            if !reply.status().is_success() {
                return Err(format!("Mojang не отдал профиль игрока: {}", reply.status()));
            }
            proof["profile"] = signed_profile(&reply.json().await.map_err(|e| e.to_string())?)?;
        }
        if let Some(fields) = proof.as_object_mut() {
            fields.remove("key");
            fields.remove("items");
        }
        Ok(proof)
    }

    async fn post(claim: &Value) -> Result<reqwest::Response, String> {
        http(Service::Minecraft)?.post(WEARERS_URL).json(claim).send().await.map_err(|e| e.to_string())
    }

    async fn upload(skin: &SharedSkin) -> Result<(), String> {
        let reply = http(Service::Minecraft)?
            .put(format!("{SKINS_URL}/{}", skin.hash))
            .header("content-type", "image/png")
            .body(skin.bytes.clone())
            .send()
            .await
            .map_err(|e| e.to_string())?;
        match reply.status().as_u16() {
            200 => Ok(()),
            status => Err(format!("playbm.app не принял скин {status}: {}", reply.text().await.unwrap_or_default())),
        }
    }

    async fn send(&self, key: &str, look: &Look) -> Result<(), String> {
        if let Some(skin) = &look.skin {
            Self::upload(skin).await?;
        }
        let mut claim = self.claim(key, &look.items, look.skin_mark().as_ref(), look.bm).await?;
        if let Some(cape) = &look.cape {
            claim["cape"] = json!(cape);
        }
        let mut reply = Self::post(&claim).await?;
        if let (409, Some(licence)) = (reply.status().as_u16(), &self.licence) {
            claim["owner"] = licence.ownership(key, &look.items).await?;
            reply = Self::post(&claim).await?;
            if reply.status().is_success() {
                launcher_log::append_line("Ник был занят другим игроком — вернул его владельцу");
            }
        }
        match reply.status().as_u16() {
            200 => Ok(()),
            409 => Err("этот ник уже занят другим игроком".into()),
            status => Err(format!("playbm.app ответил {status}: {}", reply.text().await.unwrap_or_default())),
        }
    }
}

fn http(service: Service) -> Result<reqwest::Client, String> {
    net::client_builder_as(service, concat!("bm-launcher/", env!("CARGO_PKG_VERSION")))?
        .timeout(Duration::from_secs(20))
        .build()
        .map_err(|e| e.to_string())
}

async fn deliver(player: &Player, look: &Look) -> Result<(), String> {
    let mut memo = read_memo();
    let now = chrono::Utc::now().timestamp();
    let before = memo.sent.get(&player.id).cloned();
    if !stale(before.as_ref(), look, now) {
        return Ok(());
    }
    if memo.key.len() != 64 {
        memo.key = random_hex::<32>();
        save_memo(&memo)?;
    }
    player.send(&memo.key, look).await?;
    memo.sent.insert(player.id.clone(), Sent { items: look.items.clone(), at: now, skin: look.skin_mark(), bm: look.bm, cape: look.cape.clone() });
    save_memo(&memo)?;
    if before.as_ref().map(|sent| &sent.items) != Some(&look.items) {
        launcher_log::append_line(&format!("Костюм: {} ({:?})", if look.items.is_empty() { "убран из общего списка" } else { "теперь его видят друзья" }, player.kind));
    }
    if before.as_ref().map(|sent| sent.bm) != Some(look.bm) {
        launcher_log::append_line(if look.bm { "Значок BM: игроки с BM Launcher увидят Пикселя у ника в табе" } else { "Значок BM: больше не показывается" });
    }
    if before.as_ref().and_then(|sent| sent.cape.as_ref()) != look.cape.as_ref() {
        launcher_log::append_line(if look.cape.is_some() { "Плащ: теперь его видят другие игроки с BM Launcher" } else { "Плащ: другим больше не показывается" });
    }
    if before.and_then(|sent| sent.skin) != look.skin_mark() {
        launcher_log::append_line(if look.skin.is_some() { "Скин: теперь его видят другие игроки с BM Launcher" } else { "Скин: другим больше не показывается" });
    }
    Ok(())
}

async fn watch() {
    let mut before: BTreeMap<String, Look> = BTreeMap::new();
    let mut waiting: BTreeMap<String, Instant> = BTreeMap::new();
    let mut troubled: BTreeSet<String> = BTreeSet::new();
    loop {
        let now = players().clone();
        for player in now {
            if let Err(e) = player.follow_skin() {
                if troubled.insert(player.id.clone()) {
                    launcher_log::append_line(&format!("Скин: скин аккаунта не передан моду — {e}"));
                }
            }
            let look = Look::of(&player);
            let settled = before.insert(player.id.clone(), look.clone()).is_none_or(|old| old == look);
            if !settled || waiting.get(&player.id).is_some_and(|since| since.elapsed() < RETRY_AFTER) {
                continue;
            }
            match deliver(&player, &look).await {
                Ok(()) => {
                    waiting.remove(&player.id);
                }
                Err(e) => {
                    launcher_log::append_line(&format!("Костюм: друзьям пока не показать ({:?}) — {e}", player.kind));
                    waiting.insert(player.id, Instant::now());
                }
            }
        }
        tokio::time::sleep(LOOK_EVERY).await;
    }
}

pub fn playing(auth: &LaunchAuth) {
    {
        let mut list = players();
        for player in Player::of(auth) {
            if player.kind != Kind::Offline && !player.unplugged {
                tauri::async_runtime::spawn(player.clone().renew_skin());
            }
            list.retain(|known| known.id != player.id);
            list.push(player);
        }
    }
    if !WATCHING.swap(true, Ordering::SeqCst) {
        tauri::async_runtime::spawn(watch());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn crown() -> Items {
        Items::from([("hat".to_string(), "crown".to_string())])
    }

    fn dressed(items: Items) -> Look {
        Look { items, skin: None, bm: false, cape: None }
    }

    fn skinned(hash: &str) -> Look {
        Look { items: Items::new(), skin: Some(SharedSkin { hash: hash.into(), slim: false, bytes: vec![1] }), bm: false, cape: None }
    }

    #[test]
    fn sends_only_when_something_changed() {
        let sent = Sent { items: crown(), at: 1000, skin: None, bm: false, cape: None };
        assert!(!stale(None, &dressed(Items::new()), 1000));
        assert!(stale(None, &dressed(crown()), 1000));
        assert!(!stale(Some(&sent), &dressed(crown()), 2000));
        assert!(stale(Some(&sent), &dressed(Items::new()), 2000));
        assert!(stale(Some(&sent), &dressed(crown()), 1001 + RENEW_SECS));
        assert!(!stale(Some(&Sent { items: Items::new(), at: 0, skin: None, bm: false, cape: None }), &dressed(Items::new()), 1001 + RENEW_SECS));
    }

    #[test]
    fn a_shared_skin_counts_as_something_to_send() {
        assert!(stale(None, &skinned("aa"), 1000));
        let sent = Sent { items: Items::new(), at: 1000, skin: Some(SentSkin { hash: "aa".into(), slim: false }), bm: false, cape: None };
        assert!(!stale(Some(&sent), &skinned("aa"), 2000));
        assert!(stale(Some(&sent), &skinned("bb"), 2000));
        assert!(stale(Some(&sent), &dressed(Items::new()), 2000));
        assert!(stale(Some(&sent), &skinned("aa"), 1001 + RENEW_SECS));
        let old: Sent = serde_json::from_str(r#"{"items":{},"at":5}"#).unwrap();
        assert_eq!(old.skin, None);
    }

    #[test]
    fn a_drawn_cape_is_sent_and_taken_back() {
        let caped = |cape: &str| Look { cape: Some(cape.into()), ..dressed(Items::new()) };
        let sent = Sent { items: Items::new(), at: 1000, skin: None, bm: false, cape: Some("aa".into()) };
        assert!(stale(None, &caped("aa"), 1000));
        assert!(!stale(Some(&sent), &caped("aa"), 2000));
        assert!(stale(Some(&sent), &caped("bb"), 2000));
        assert!(stale(Some(&sent), &dressed(Items::new()), 2000));
    }

    #[tokio::test]
    async fn offline_nick_and_tokens_stay_home() {
        let offline = Player::of(&LaunchAuth::offline("Vasya"));
        assert_eq!(offline.len(), 1);
        assert_eq!(offline[0].id, "235c406e07aa39f0a43ccb3b05e0525d");
        assert!(!offline[0].claim("k", &crown(), None, false).await.unwrap().to_string().contains("Vasya"));
        let mark = SentSkin { hash: "ab".into(), slim: true };
        assert_eq!(offline[0].claim("k", &crown(), Some(&mark), false).await.unwrap()["skin"]["slim"], true);
        let auth = LaunchAuth { name: "Vasya".into(), uuid: Some("069a79f4-44e9-4726-a5be-fca90e38aaf5".into()), token: "SECRET".into(), agent: None, ely: false, unplugged: false };
        let licensed = Player::of(&auth);
        assert_eq!(licensed.iter().map(|p| p.kind).collect::<Vec<_>>(), [Kind::Microsoft, Kind::Offline]);
        assert_eq!(licensed[1].id, offline[0].id);
        assert_eq!(licensed[0].owner, licensed[1].owner);
        assert_ne!(licensed[1].owner, offline[0].owner);
        assert!(licensed[1].token.is_empty());
        assert!(offline[0].licence.is_none());
        assert_eq!(licensed[1].licence.as_ref().map(|own| own.kind), Some(Kind::Microsoft));
        assert_eq!(Player::of(&LaunchAuth { ely: true, ..auth })[0].kind, Kind::Ely);
    }

    #[test]
    fn an_ely_claim_carries_the_skin() {
        let mark = SentSkin { hash: "ab".into(), slim: true };
        let claim = ely_claim("Vasya", "bm00", "k", &crown(), Some(&mark));
        assert_eq!(claim["kind"], "ely");
        assert_eq!(claim["skin"], json!({ "hash": "ab", "slim": true }));
        assert!(ely_claim("Vasya", "bm00", "k", &crown(), None).get("skin").is_none());
    }

    #[test]
    fn takes_only_a_signed_profile() {
        let profile = json!({ "id": "x", "properties": [{ "name": "other" }, { "name": "textures", "value": "dg==", "signature": "cw==", "extra": 1 }] });
        assert_eq!(signed_profile(&profile).unwrap(), json!({ "value": "dg==", "signature": "cw==" }));
        assert!(signed_profile(&json!({ "properties": [{ "name": "textures", "value": "dg==" }] })).is_err());
        assert!(signed_profile(&json!({})).is_err());
    }

    #[tokio::test]
    #[ignore]
    async fn real_server_takes_an_offline_costume() {
        let player = Player::of(&LaunchAuth::offline(&format!("t{}", random_hex::<6>()))).remove(0);
        let key = random_hex::<32>();
        player.send(&key, &dressed(crown())).await.unwrap();
        assert!(player.send(&random_hex::<32>(), &dressed(crown())).await.is_err());
        player.send(&key, &dressed(Items::new())).await.unwrap();
    }
}
