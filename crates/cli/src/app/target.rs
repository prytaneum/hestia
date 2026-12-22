use api::protocol::Endpoint;
use clap::Args;

pub const GLOBAL_HEADING: &str = "Global options";

#[derive(Debug, Args)]
pub struct Target {
    #[arg(
        short = 'c',
        long,
        global = true,
        help_heading = GLOBAL_HEADING,
        env = "HESTIA_CONTEXT",
        value_name = "NAME",
        help = "Context to use instead of the current one"
    )]
    pub context: Option<String>,
    #[arg(
        short = 'H',
        long,
        global = true,
        help_heading = GLOBAL_HEADING,
        env = "HESTIA_HOST",
        value_name = "ENDPOINT",
        help = "Daemon endpoint to use instead of a context"
    )]
    pub host: Option<Endpoint>,
}
