//! `hestia play` — launch an instance: the sole one directly, a pick among
//! several, or what was played lately with `--recent`.

use anyhow::{bail, Result};

use crate::commands::instance;
use crate::support::daemon::connect;
use crate::support::entry::entry_label;
use crate::ui;

#[derive(clap::Args)]
pub struct Play {
    /// Instance name or id; the sole instance launches directly
    instance: Option<String>,
    #[command(flatten)]
    flags: instance::LaunchFlags,
    #[command(flatten)]
    join: instance::Join,
    #[arg(
        long,
        conflicts_with_all = ["instance", "world", "server", "realm"],
        help = "Pick from what was played lately and go straight back to it"
    )]
    recent: bool,
}

pub async fn run(play: Play) -> Result<()> {
    let client = connect().await?;
    let (reference, quick_play) = if play.recent {
        let recent = instance::recent::pick(&client).await?;
        (recent.instance, Some(recent.target))
    } else {
        let reference = match play.instance {
            Some(reference) => reference,
            None => pick_instance(&client).await?,
        };
        (reference, play.join.target())
    };
    play.flags.launch(&client, &reference, quick_play).await
}

async fn pick_instance(client: &client::Client) -> Result<String> {
    let instances = client.instance().list().await?;
    match instances.len() {
        0 => bail!("no instances yet (hestia instance create)"),
        1 => Ok(instances[0].name.clone()),
        _ => {
            let labels: Vec<String> = instances
                .iter()
                .map(|i| entry_label(&i.name, &i.flavor, &i.game_version))
                .collect();
            let index = ui::select("what do you want to play?", &labels)?;
            Ok(instances[index].name.clone())
        }
    }
}
