use api::catalog::{Category, ListCategories};
use clap::Args;
use client::{Client, ClientError};

use super::scope::{Scope, ScopeArgs};
use crate::app::App;
use crate::ui::{Table, usage_error};

#[derive(Debug, Args)]
#[command(after_help = "Example:\n  hestia server content categories survival")]
pub struct Categories {
    #[command(flatten)]
    scope: ScopeArgs,
}

pub async fn run(app: &App, args: Categories) -> Result<(), ClientError> {
    let client = app.client()?;
    let scope = args.scope.resolve(&client).await?;
    let categories = list(&client, &scope).await?;
    app.output.show(&categories, |categories| {
        Table::new(
            ["CATEGORY", "NAME", "GROUP"],
            categories.iter().map(|category| {
                [
                    category.id.clone(),
                    category.name.clone(),
                    category.group.clone().unwrap_or_else(|| "-".to_owned()),
                ]
            }),
        )
    })
}

pub async fn pick(
    client: &Client,
    scope: &Scope,
    wanted: &[String],
) -> Result<Vec<Vec<String>>, ClientError> {
    if wanted.is_empty() {
        return Ok(Vec::new());
    }
    let categories = list(client, scope).await?;
    Ok(wanted
        .iter()
        .map(|wanted| {
            let found = categories.iter().find(|category| matches(category, wanted));
            let Some(category) = found else {
                usage_error(format_args!(
                    "{} has no category {wanted:?}, see `hestia server content categories`",
                    scope.provider.name
                ));
            };
            vec![category.id.clone()]
        })
        .collect())
}

async fn list(client: &Client, scope: &Scope) -> Result<Vec<Category>, ClientError> {
    let route = ListCategories {
        provider: scope.provider.id.clone(),
        kind: scope.kind,
    };
    client.send(&route, &()).await
}

fn matches(category: &Category, wanted: &str) -> bool {
    category.id == wanted || category.name.to_lowercase() == wanted.to_lowercase()
}
