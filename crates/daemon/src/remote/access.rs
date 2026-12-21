use std::path::Path;
use std::sync::Arc;

use api::pairing::Fingerprint;
use api::protocol::TLS_SERVER_NAME;
use rcgen::{CertificateParams, ExtendedKeyUsagePurpose, KeyPair, KeyUsagePurpose};
use rustls::RootCertStore;
use rustls::ServerConfig;
use rustls::pki_types::PrivatePkcs8KeyDer;
use rustls::server::WebPkiClientVerifier;
use tokio_rustls::TlsAcceptor;

use super::authority::Authority;
use super::authority::common_name;
use super::paired_clients::PairedClients;
use super::pairing::Pairing;
use crate::DaemonError;

pub struct RemoteAccess {
    authority: Authority,
    clients: PairedClients,
    pairing: Pairing,
    port: u16,
}

impl RemoteAccess {
    pub fn open(dir: &Path, port: u16) -> Result<Self, DaemonError> {
        Ok(Self {
            authority: Authority::load_or_create(dir)?,
            clients: PairedClients::load(dir)?,
            pairing: Pairing::default(),
            port,
        })
    }

    pub fn fingerprint(&self) -> Fingerprint {
        self.authority.fingerprint()
    }

    pub fn port(&self) -> u16 {
        self.port
    }

    pub fn acceptor(&self) -> Result<TlsAcceptor, DaemonError> {
        acceptor(&self.authority)
    }

    pub fn authority(&self) -> &Authority {
        &self.authority
    }

    pub fn clients(&self) -> &PairedClients {
        &self.clients
    }

    pub fn pairing(&self) -> &Pairing {
        &self.pairing
    }
}

const ALPN_HTTP1: &[u8] = b"http/1.1";

pub(super) fn acceptor(authority: &Authority) -> Result<TlsAcceptor, DaemonError> {
    let key = KeyPair::generate()?;
    let mut params = CertificateParams::new(vec![TLS_SERVER_NAME.to_owned()])?;
    params.distinguished_name = common_name(TLS_SERVER_NAME);
    params.key_usages = vec![KeyUsagePurpose::DigitalSignature];
    params.extended_key_usages = vec![ExtendedKeyUsagePurpose::ServerAuth];
    params.use_authority_key_identifier_extension = true;
    let certificate = params.signed_by(&key, authority.issuer())?;

    let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
    let mut roots = RootCertStore::empty();
    roots.add(authority.certificate().clone())?;
    let verifier = WebPkiClientVerifier::builder_with_provider(Arc::new(roots), provider.clone())
        .allow_unauthenticated()
        .build()
        .map_err(|error| rustls::Error::General(error.to_string()))?;

    let mut config = ServerConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()?
        .with_client_cert_verifier(verifier)
        .with_single_cert(
            vec![certificate.der().clone(), authority.certificate().clone()],
            PrivatePkcs8KeyDer::from(key.serialize_der()).into(),
        )?;
    config.alpn_protocols = vec![ALPN_HTTP1.to_vec()];
    Ok(TlsAcceptor::from(Arc::new(config)))
}
