//! Random secrets of one launch, drawn from the OS and never logged.

use tauri::State;

pub(crate) fn random_hex(len: usize) -> Option<String> {
    let mut bytes = vec![0u8; len];
    getrandom::fill(&mut bytes).ok()?;
    Some(bytes.iter().map(|byte| format!("{byte:02x}")).collect())
}

/// Demanded by every `hestia-image` request. Only the app page is handed it; a plugin's
/// frame, `Frame` page or worker never is.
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
