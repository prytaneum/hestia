use api::servers::ListSoftware;
use client::ClientError;

use crate::app::App;
use crate::ui::Table;

pub async fn run(app: &App) -> Result<(), ClientError> {
    let software = app.client()?.send(&ListSoftware {}, &()).await?;
    app.output.show(&software, |software| {
        Table::new(
            ["SOFTWARE", "NAME"],
            software
                .iter()
                .map(|software| [software.id.clone(), software.name.clone()]),
        )
    })
}
