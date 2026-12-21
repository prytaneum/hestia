use api::clients::PairedClient;
use api::pairing::{CreatePairing, Join, JoinRequest, JoinResponse, JoinToken, PairingToken};
use chrono::Utc;
use rcgen::CertificateSigningRequestParams;

use crate::ApiError;
use crate::http::{Access, Ctx, Routes};
use crate::remote::PAIRING_TTL;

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
    let csr =
        CertificateSigningRequestParams::from_pem(&request.csr).map_err(ApiError::InvalidCsr)?;
    if !remote.pairing().redeem(&request.secret) {
        return Err(ApiError::InvalidToken);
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

fn client_name(raw: &str) -> Result<String, ApiError> {
    let name = raw.trim();
    let count = name.chars().count();
    if count == 0 || count > MAX_NAME_CHARS || name.chars().any(char::is_control) {
        return Err(ApiError::InvalidClientName);
    }
    Ok(name.to_owned())
}
