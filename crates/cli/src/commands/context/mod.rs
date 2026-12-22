mod add;
mod ls;

use clap::Subcommand;
use client::ClientError;

use self::add::Add;
use crate::app::App;
use crate::ui::Confirm;

#[derive(Debug, Subcommand)]
pub enum ContextCommand {
    #[command(
        visible_alias = "list",
        about = "List contexts, the current one is marked with *"
    )]
    Ls,
    #[command(about = "Add a context, pairing with the daemon when its endpoint is tcp")]
    Add(Add),
    #[command(about = "Set the current context")]
    Use {
        #[arg(help = "Context to switch to")]
        name: String,
    },
    #[command(
        visible_alias = "remove",
        about = "Remove a context and its credentials"
    )]
    Rm {
        #[arg(help = "Context to remove")]
        name: String,
        #[command(flatten)]
        confirm: Confirm,
    },
}

impl ContextCommand {
    pub async fn run(self, app: &App) -> Result<(), ClientError> {
        match self {
            Self::Ls => ls::run(app),
            Self::Add(args) => add::run(app, args).await,
            Self::Use { name } => {
                app.store.get(&name)?;
                app.store.set_current(&name)?;
                app.output
                    .note(format_args!("Current context is now {name}"));
                Ok(())
            }
            Self::Rm { name, confirm } => {
                confirm.ask(format_args!("Remove context {name} and its credentials?"));
                app.store.remove(&name)?;
                app.output.note(format_args!("Removed context {name}"));
                Ok(())
            }
        }
    }
}
