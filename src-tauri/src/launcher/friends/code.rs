use iroh::SecretKey;
use rand::{rngs::OsRng, RngCore};
use ring::pbkdf2;
use std::num::NonZeroU32;

const LETTERS: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";
const LENGTH: usize = 12;
const SALT: &[u8] = b"bmlauncher/friends/code/1";
const ROUNDS: NonZeroU32 = NonZeroU32::new(300_000).unwrap();

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Code(String);

impl Code {
    pub fn random() -> Self {
        let bits = OsRng.next_u64();
        Self((0..LENGTH).map(|i| LETTERS[(bits >> (i * 5)) as usize & 31] as char).collect())
    }

    pub fn parse(text: &str) -> Option<Self> {
        let code: String = text
            .chars()
            .filter(|c| !c.is_whitespace() && *c != '-')
            .map(|c| match c.to_ascii_uppercase() {
                'O' => '0',
                'I' | 'L' => '1',
                c => c,
            })
            .collect();
        let good = code.len() == LENGTH && code.bytes().all(|b| LETTERS.contains(&b));
        good.then_some(Self(code))
    }

    pub fn text(&self) -> String {
        format!("{}-{}-{}", &self.0[..4], &self.0[4..8], &self.0[8..])
    }

    pub async fn keys(&self) -> Result<(SecretKey, [u8; 16]), String> {
        let code = self.0.clone();
        tokio::task::spawn_blocking(move || {
            let mut out = [0; 48];
            pbkdf2::derive(pbkdf2::PBKDF2_HMAC_SHA256, ROUNDS, SALT, code.as_bytes(), &mut out);
            let (mut key, mut token) = ([0; 32], [0; 16]);
            key.copy_from_slice(&out[..32]);
            token.copy_from_slice(&out[32..]);
            (SecretKey::from_bytes(&key), token)
        })
        .await
        .map_err(|_| super::UNAVAILABLE.into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn code_survives_dictation() {
        let code = Code::random();
        assert_eq!(code.text().len(), 14);
        assert_eq!(Code::parse(&code.text()), Some(code.clone()));
        assert_eq!(Code::parse(&code.text().to_lowercase().replace('-', " ")), Some(code));
        assert_eq!(Code::parse("oil0-1234-abcd"), Code::parse("0110-1234-ABCD"));
        for bad in ["", "1234-5678", "1234-5678-9ABU", "1234-5678-9ABCD", "привет-друзья"] {
            assert!(Code::parse(bad).is_none(), "{bad}");
        }
        assert_ne!(Code::random(), Code::random());
    }

    #[tokio::test]
    async fn both_sides_find_the_same_door() {
        let a = Code::parse("7K4P-9QXM-2TWD").unwrap().keys().await.unwrap();
        let b = Code::parse("7k4p9qxm2twd").unwrap().keys().await.unwrap();
        let other = Code::parse("7K4P-9QXM-2TWE").unwrap().keys().await.unwrap();
        assert_eq!((a.0.public(), a.1), (b.0.public(), b.1));
        assert_ne!(a.0.public(), other.0.public());
    }
}
