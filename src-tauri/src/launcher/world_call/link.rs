use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use iroh::EndpointId;

const PREFIX: &str = "bmlauncher://join?code=";
const ID_LEN: usize = 32;
pub const SECRET_LEN: usize = 16;
const CODE_LEN: usize = 64;
const PRIVATE: char = 'p';
const DIRECT: char = 'd';
const BAD: &str = "Ссылка на мир не читается, попроси друга прислать новую";

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Way {
    Private,
    Direct,
}

pub type Secret = [u8; SECRET_LEN];

pub fn new_secret() -> Secret {
    use rand::RngCore;
    let mut secret = [0u8; SECRET_LEN];
    rand::rngs::OsRng.fill_bytes(&mut secret);
    secret
}

pub fn make(host: EndpointId, secret: &Secret, way: Way) -> String {
    let mark = match way {
        Way::Private => PRIVATE,
        Way::Direct => DIRECT,
    };
    let mut raw = Vec::with_capacity(ID_LEN + SECRET_LEN);
    raw.extend_from_slice(host.as_bytes());
    raw.extend_from_slice(secret);
    format!("{PREFIX}{mark}{}", URL_SAFE_NO_PAD.encode(raw))
}

pub fn checked(code: &str) -> Result<String, String> {
    let code = code.trim();
    read(code).map(|_| code.to_string())
}

pub fn read(text: &str) -> Result<(EndpointId, Secret, Way), String> {
    let text = text.trim();
    let code = text.strip_prefix(PREFIX).unwrap_or(text);
    let (way, code) = match (code.strip_prefix(PRIVATE), code.strip_prefix(DIRECT)) {
        (Some(rest), _) => (Way::Private, rest),
        (_, Some(rest)) => (Way::Direct, rest),
        _ => return Err(BAD.into()),
    };
    if code.len() != CODE_LEN {
        return Err(BAD.into());
    }
    let raw = URL_SAFE_NO_PAD.decode(code).map_err(|_| BAD.to_string())?;
    let (id, secret) = raw.split_at_checked(ID_LEN).ok_or(BAD)?;
    let id: [u8; ID_LEN] = id.try_into().map_err(|_| BAD.to_string())?;
    let secret: Secret = secret.try_into().map_err(|_| BAD.to_string())?;
    let host = EndpointId::from_bytes(&id).map_err(|_| BAD.to_string())?;
    Ok((host, secret, way))
}
