use std::io::ErrorKind;
use std::path::Path;

use api::pairing::Fingerprint;
use common::fs::write_private;
use rcgen::{
    BasicConstraints, CertificateParams, CertificateSigningRequestParams, DistinguishedName,
    DnType, ExtendedKeyUsagePurpose, IsCa, Issuer, KeyPair, KeyUsagePurpose,
};
use rustls::pki_types::CertificateDer;
use rustls::pki_types::pem::PemObject;

use crate::DaemonError;

const CA_CERT: &str = "ca.pem";
const CA_KEY: &str = "ca-key.pem";
const CA_NAME: &str = "Hestia daemon CA";
const CLIENT_NAME: &str = "Hestia client";

pub struct Authority {
    issuer: Issuer<'static, KeyPair>,
    certificate: CertificateDer<'static>,
    fingerprint: Fingerprint,
}

impl Authority {
    pub fn load_or_create(dir: &Path) -> Result<Self, DaemonError> {
        let cert_path = dir.join(CA_CERT);
        let key_path = dir.join(CA_KEY);
        match (read(&cert_path)?, read(&key_path)?) {
            (Some(cert_pem), Some(key_pem)) => {
                let issuer = Issuer::from_ca_cert_pem(&cert_pem, KeyPair::from_pem(&key_pem)?)?;
                let certificate = CertificateDer::from_pem_slice(cert_pem.as_bytes())
                    .map_err(|error| rustls::Error::General(error.to_string()))?;
                Ok(Self::new(issuer, certificate))
            }
            _ => Self::create(&cert_path, &key_path),
        }
    }

    fn create(cert_path: &Path, key_path: &Path) -> Result<Self, DaemonError> {
        let key = KeyPair::generate()?;
        let mut params = CertificateParams::default();
        params.distinguished_name = common_name(CA_NAME);
        params.is_ca = IsCa::Ca(BasicConstraints::Constrained(0));
        params.key_usages = vec![
            KeyUsagePurpose::KeyCertSign,
            KeyUsagePurpose::CrlSign,
            KeyUsagePurpose::DigitalSignature,
        ];
        let certificate = params.self_signed(&key)?;
        write_private(key_path, key.serialize_pem().as_bytes())
            .map_err(DaemonError::io(key_path.display()))?;
        write_private(cert_path, certificate.pem().as_bytes())
            .map_err(DaemonError::io(cert_path.display()))?;

        let authority = Self::new(Issuer::new(params, key), certificate.der().clone());
        tracing::info!(fingerprint = %authority.fingerprint, "created certificate authority");
        Ok(authority)
    }

    fn new(issuer: Issuer<'static, KeyPair>, certificate: CertificateDer<'static>) -> Self {
        let fingerprint = Fingerprint::of(&certificate);
        Self {
            issuer,
            certificate,
            fingerprint,
        }
    }

    pub fn fingerprint(&self) -> Fingerprint {
        self.fingerprint
    }

    pub fn certificate(&self) -> &CertificateDer<'static> {
        &self.certificate
    }

    pub fn issuer(&self) -> &Issuer<'static, KeyPair> {
        &self.issuer
    }

    pub fn issue_client(
        &self,
        request: CertificateSigningRequestParams,
    ) -> Result<(String, Fingerprint), DaemonError> {
        let mut params = CertificateParams::default();
        params.distinguished_name = common_name(CLIENT_NAME);
        params.key_usages = vec![KeyUsagePurpose::DigitalSignature];
        params.extended_key_usages = vec![ExtendedKeyUsagePurpose::ClientAuth];
        params.use_authority_key_identifier_extension = true;
        let signed = CertificateSigningRequestParams {
            params,
            public_key: request.public_key,
        }
        .signed_by(&self.issuer)?;
        Ok((signed.pem(), Fingerprint::of(signed.der())))
    }
}

pub(super) fn common_name(name: &str) -> DistinguishedName {
    let mut distinguished_name = DistinguishedName::new();
    distinguished_name.push(DnType::CommonName, name);
    distinguished_name
}

fn read(path: &Path) -> Result<Option<String>, DaemonError> {
    match std::fs::read_to_string(path) {
        Ok(contents) => Ok(Some(contents)),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(DaemonError::io(path.display())(error)),
    }
}
