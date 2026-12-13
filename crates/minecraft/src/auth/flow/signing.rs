use base64::Engine;
use base64::prelude::{BASE64_STANDARD, BASE64_URL_SAFE_NO_PAD};
use chrono::{DateTime, Utc};
use p256::ecdsa::signature::Signer;
use p256::ecdsa::{Signature, SigningKey, VerifyingKey};
use p256::elliptic_curve::Generate;
use p256::pkcs8::{DecodePrivateKey, EncodePrivateKey, LineEnding};
use serde_json::{Value, json};
use uuid::Uuid;

use crate::auth::error::AuthError;

const WINDOWS_EPOCH_OFFSET: u64 = 11_644_473_600;

pub struct DeviceKey {
    pub id: Uuid,
    key: SigningKey,
    x: String,
    y: String,
}

impl DeviceKey {
    pub fn generate() -> Result<Self, AuthError> {
        Self::from_signing_key(
            Uuid::new_v4(),
            SigningKey::generate_from_rng(&mut rand::rng()),
        )
    }

    pub fn from_pem(id: Uuid, pem: &str) -> Result<Self, AuthError> {
        let key = SigningKey::from_pkcs8_pem(pem)
            .map_err(|e| AuthError::Internal(format!("invalid device key: {e}")))?;
        Self::from_signing_key(id, key)
    }

    pub fn to_pem(&self) -> Result<String, AuthError> {
        self.key
            .to_pkcs8_pem(LineEnding::LF)
            .map(|pem| pem.to_string())
            .map_err(|e| AuthError::Internal(format!("cannot encode device key: {e}")))
    }

    fn from_signing_key(id: Uuid, key: SigningKey) -> Result<Self, AuthError> {
        let point = VerifyingKey::from(&key).to_sec1_point(false);
        let coordinate = |value: Option<&[u8]>| {
            value
                .map(|bytes| BASE64_URL_SAFE_NO_PAD.encode(bytes))
                .ok_or_else(|| AuthError::Internal("device public key has no coordinates".into()))
        };
        Ok(Self {
            id,
            x: coordinate(point.x().map(AsRef::as_ref))?,
            y: coordinate(point.y().map(AsRef::as_ref))?,
            key,
        })
    }

    pub fn proof_key(&self) -> Value {
        json!({
            "kty": "EC",
            "x": self.x,
            "y": self.y,
            "crv": "P-256",
            "alg": "ES256",
            "use": "sig",
        })
    }

    pub fn sign(&self, path: &str, body: &[u8], date: DateTime<Utc>) -> String {
        let seconds = u64::try_from(date.timestamp()).unwrap_or_default();
        let filetime = (seconds + WINDOWS_EPOCH_OFFSET) * 10_000_000;

        let mut message = Vec::with_capacity(body.len() + path.len() + 32);
        message.extend_from_slice(&1_u32.to_be_bytes());
        message.push(0);
        message.extend_from_slice(&filetime.to_be_bytes());
        message.push(0);
        message.extend_from_slice(b"POST");
        message.push(0);
        message.extend_from_slice(path.as_bytes());
        message.push(0);
        message.push(0);
        message.extend_from_slice(body);
        message.push(0);

        let signature: Signature = self.key.sign(&message);

        let mut header = Vec::with_capacity(76);
        header.extend_from_slice(&1_u32.to_be_bytes());
        header.extend_from_slice(&filetime.to_be_bytes());
        header.extend_from_slice(&signature.to_bytes());
        BASE64_STANDARD.encode(header)
    }
}
