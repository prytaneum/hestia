use api::pairing::{Join, JoinRequest, JoinToken};
use api::protocol::Endpoint;
use rcgen::{CertificateParams, KeyPair};

use crate::{Client, ClientError, Credentials, transport};

impl Client {
    pub async fn join(
        endpoint: Endpoint,
        token: &JoinToken,
        name: &str,
    ) -> Result<Credentials, ClientError> {
        if !matches!(endpoint, Endpoint::Tcp { .. }) {
            return Err(ClientError::NotTcp(endpoint.to_string()));
        }
        let key = KeyPair::generate()?;
        let csr = CertificateParams::default()
            .serialize_request(&key)?
            .pem()?;
        let client = Self::with_tls(endpoint, Some(transport::client_config(token.ca, None)?));
        let response = client
            .send(
                &Join {},
                &JoinRequest {
                    secret: token.secret.clone(),
                    name: name.to_owned(),
                    csr,
                },
            )
            .await?;
        Ok(Credentials {
            ca: token.ca,
            certificate: response.certificate,
            key: key.serialize_pem(),
        })
    }
}
