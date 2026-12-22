use api::clients::PairedClient;
use api::pairing::{CreatePairing, Join, JoinRequest, JoinResponse, JoinToken, PairingToken};
use chrono::Utc;
use common::text::label;
use rcgen::CertificateSigningRequestParams;

use crate::error::{ApiError, RequestError};
use crate::middleware::Access;
use crate::remote::PAIRING_TTL;
use crate::router::{Ctx, Routes};

const MAX_NAME_CHARS: usize = 64;

pub fn register(routes: &mut Routes) {
    routes.add(Access::Local, create).add(Access::Public, join);
}

async fn create(ctx: Ctx, _: CreatePairing, (): ()) -> Result<PairingToken, ApiError> {
    let remote = ctx.state.remote()?;
    Ok(PairingToken {
        token: JoinToken {
            ca: remote.fingerprint(),
            secret: remote.pairing().issue(),
        },
        port: remote.port(),
        expires_in_secs: PAIRING_TTL.as_secs(),
    })
}

async fn join(ctx: Ctx, _: Join, request: JoinRequest) -> Result<JoinResponse, ApiError> {
    let remote = ctx.state.remote()?;
    let name = client_name(&request.name)?;
    let csr = CertificateSigningRequestParams::from_pem(&request.csr)
        .map_err(RequestError::InvalidCsr)?;
    if !remote.pairing().redeem(&request.secret) {
        return Err(RequestError::InvalidToken.into());
    }
    let (certificate, fingerprint) = remote.authority().issue_client(csr)?;
    let client = PairedClient {
        id: fingerprint.id(),
        name,
        fingerprint,
        paired_at: Utc::now(),
    };
    tracing::info!(peer = ?ctx.peer, id = %client.id, name = %client.name, "paired a client");
    remote.clients().add(client)?;
    Ok(JoinResponse { certificate })
}

fn client_name(raw: &str) -> Result<String, RequestError> {
    label(raw, MAX_NAME_CHARS).ok_or(RequestError::InvalidClientName)
}
