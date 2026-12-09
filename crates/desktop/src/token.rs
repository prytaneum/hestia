//! Random secrets of one launch, drawn from the OS and never logged.

use tauri::State;

pub(crate) fn random_hex(len: usize) -> Option<String> {
    let mut bytes = vec![0u8; len];
    getrandom::fill(&mut bytes).ok()?;
    Some(bytes.iter().map(|byte| format!("{byte:02x}")).collect())
}

/// What the `hestia-image` scheme demands of every request. Only the trusted app page is handed it
/// (`image_token`); a plugin's frame, `Frame` document or worker never sees it, so the shell asks
/// the daemon for an image on no plugin's behalf.
pub struct ImageToken(String);

impl ImageToken {
    pub fn generate() -> Option<Self> {
        random_hex(32).map(Self)
    }

    pub fn value(&self) -> &str {
        &self.0
    }

    pub fn admits(&self, presented: &str) -> bool {
        presented.len() == self.0.len()
            && presented
                .bytes()
                .zip(self.0.bytes())
                .fold(0u8, |diff, (a, b)| diff | (a ^ b))
                == 0
    }
}

#[tauri::command]
pub fn image_token(token: State<'_, ImageToken>) -> String {
    token.value().to_owned()
}
