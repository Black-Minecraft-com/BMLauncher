use std::sync::{Arc, Mutex};

use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::client::WebPkiServerVerifier;
use rustls::crypto::{ring, CryptoProvider};
use rustls::pki_types::{CertificateDer, ServerName, UnixTime};
use rustls::{ClientConfig, DigitallySignedStruct, Error, RootCertStore, SignatureScheme};
use sha2::{Digest, Sha256};

use super::remote::Fault;

#[derive(Debug)]
struct PinnedVerifier {
    usual: Arc<WebPkiServerVerifier>,
    pin: Option<String>,
    seen: Seen,
}

type Seen = Arc<Mutex<Option<String>>>;

pub struct Trust {
    pub config: ClientConfig,
    pin: bool,
    seen: Seen,
}

fn fingerprint(cert: &[u8]) -> String {
    let hex: Vec<String> = Sha256::digest(cert).iter().map(|b| format!("{b:02X}")).collect();
    hex.join(":")
}

impl ServerCertVerifier for PinnedVerifier {
    fn verify_server_cert(
        &self,
        end_entity: &CertificateDer<'_>,
        intermediates: &[CertificateDer<'_>],
        server_name: &ServerName<'_>,
        ocsp: &[u8],
        now: UnixTime,
    ) -> Result<ServerCertVerified, Error> {
        self.usual.verify_server_cert(end_entity, intermediates, server_name, ocsp, now).or_else(|e| {
            let shown = fingerprint(end_entity);
            if self.pin.as_deref() == Some(shown.as_str()) {
                return Ok(ServerCertVerified::assertion());
            }
            *self.seen.lock().unwrap_or_else(|e| e.into_inner()) = Some(shown);
            Err(e)
        })
    }

    fn verify_tls12_signature(&self, message: &[u8], cert: &CertificateDer<'_>, dss: &DigitallySignedStruct) -> Result<HandshakeSignatureValid, Error> {
        self.usual.verify_tls12_signature(message, cert, dss)
    }

    fn verify_tls13_signature(&self, message: &[u8], cert: &CertificateDer<'_>, dss: &DigitallySignedStruct) -> Result<HandshakeSignatureValid, Error> {
        self.usual.verify_tls13_signature(message, cert, dss)
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.usual.supported_verify_schemes()
    }
}

impl Trust {
    pub fn new(pin: Option<&str>) -> Result<Self, String> {
        let provider: Arc<CryptoProvider> = Arc::new(ring::default_provider());
        let roots = RootCertStore { roots: webpki_roots::TLS_SERVER_ROOTS.to_vec() };
        let usual = WebPkiServerVerifier::builder_with_provider(Arc::new(roots), provider.clone()).build().map_err(|e| e.to_string())?;
        let seen = Seen::default();
        let verifier = PinnedVerifier { usual, pin: pin.map(str::to_string), seen: seen.clone() };
        let config = ClientConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()
            .map_err(|e| e.to_string())?
            .dangerous()
            .with_custom_certificate_verifier(Arc::new(verifier))
            .with_no_client_auth();
        Ok(Self { config, pin: pin.is_some(), seen })
    }

    pub fn explain(&self, fault: Fault) -> Fault {
        match self.seen.lock().unwrap_or_else(|e| e.into_inner()).take() {
            Some(fingerprint) => Fault::Untrusted { fingerprint, changed: self.pin },
            None => fault,
        }
    }
}
