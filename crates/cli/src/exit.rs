//! The exit-code contract, in systemd's vocabulary: 0 done or running, 3
//! answered and not running, 1 failed, 2 usage (clap's). Only a verb that asserts
//! one subject's running-ness answers 3.

use std::process::ExitCode;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExitStatus {
    Active,
    Inactive,
}

impl ExitStatus {
    pub fn running(running: bool) -> Self {
        match running {
            true => ExitStatus::Active,
            false => ExitStatus::Inactive,
        }
    }

    pub fn code(self) -> ExitCode {
        match self {
            ExitStatus::Active => ExitCode::SUCCESS,
            ExitStatus::Inactive => ExitCode::from(3),
        }
    }
}
