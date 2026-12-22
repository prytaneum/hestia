use std::fmt::Display;
use std::io::{self, IsTerminal, Write};
use std::process::exit;

use clap::Args;

use super::output::{diagnostic, usage_error};

#[derive(Debug, Args)]
pub struct Confirm {
    #[arg(short = 'y', long, help = "Do not ask for confirmation")]
    yes: bool,
}

impl Confirm {
    pub fn ask(&self, question: impl Display) {
        if !self.yes {
            confirm(question, "--yes");
        }
    }
}

pub fn confirm(question: impl Display, flag: &str) {
    if !io::stdin().is_terminal() {
        usage_error(format_args!(
            "this needs confirmation, pass {flag} to run it without a terminal"
        ));
    }
    let _ = write!(io::stderr(), "{question} [y/N] ");
    let mut answer = String::new();
    let _ = io::stdin().read_line(&mut answer);
    if !matches!(answer.trim(), "y" | "Y" | "yes") {
        diagnostic("Cancelled");
        exit(1);
    }
}
