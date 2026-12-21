use std::collections::HashMap;
use std::fmt::Write;
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

pub const PAIRING_TTL: Duration = Duration::from_secs(600);

#[derive(Debug, Default)]
pub struct Pairing {
    pending: Mutex<HashMap<String, Instant>>,
}

impl Pairing {
    pub fn issue(&self) -> String {
        let secret = rand::random::<[u8; 16]>()
            .iter()
            .fold(String::new(), |mut hex, byte| {
                let _ = write!(hex, "{byte:02x}");
                hex
            });
        let now = Instant::now();
        let mut pending = self.pending.lock().unwrap_or_else(PoisonError::into_inner);
        pending.retain(|_, expires| *expires > now);
        pending.insert(secret.clone(), now + PAIRING_TTL);
        secret
    }

    pub fn redeem(&self, secret: &str) -> bool {
        self.pending
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(secret)
            .is_some_and(|expires| expires > Instant::now())
    }
}
