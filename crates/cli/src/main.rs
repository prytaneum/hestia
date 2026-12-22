#![deny(clippy::print_stdout, clippy::print_stderr)]

mod app;
mod cli;
mod commands;
mod ui;

use std::process::ExitCode;

use app::App;
use cli::Cli;
use ui::Output;

#[tokio::main(flavor = "current_thread")]
async fn main() -> ExitCode {
    let cli = Cli::from_args();
    let output = Output::new(cli.json);
    let app = match App::new(cli.target, output) {
        Ok(app) => app,
        Err(error) => return output.fail(&error, &error.to_string(), None),
    };
    match cli.command.run(&app).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => app.fail(&error),
    }
}
