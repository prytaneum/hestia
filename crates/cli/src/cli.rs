use clap::parser::ValueSource;
use clap::{CommandFactory, FromArgMatches, Parser};

use crate::app::{GLOBAL_HEADING, Target};
use crate::commands::Command;
use crate::ui::usage_error;

#[derive(Debug, Parser)]
#[command(name = "hestia", version, about = "Hestia command line client")]
pub struct Cli {
    #[command(flatten)]
    pub target: Target,
    #[arg(
        long,
        global = true,
        help_heading = GLOBAL_HEADING,
        help = "Print results and errors as JSON"
    )]
    pub json: bool,
    #[command(subcommand)]
    pub command: Command,
}

impl Cli {
    pub fn from_args() -> Self {
        let matches = Self::command().get_matches();
        let mut cli = Self::from_arg_matches(&matches).unwrap_or_else(|error| error.exit());

        let flagged = |arg| matches.value_source(arg) == Some(ValueSource::CommandLine);
        let (context, host) = (flagged("context"), flagged("host"));
        if (context || host) && !cli.command.uses_target() {
            usage_error("this command only acts on this computer, remove --context and --host");
        }
        if context && !host {
            cli.target.host = None;
        }
        cli
    }
}
