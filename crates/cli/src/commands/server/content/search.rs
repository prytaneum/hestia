use api::catalog::{Environment, SearchCatalog, SearchQuery, Sort};
use clap::{Args, ValueEnum};
use client::ClientError;
use common::pagination::Page;

use super::categories;
use super::scope::ScopeArgs;
use crate::app::App;
use crate::ui::{Table, usage_error};

const PAGE_SIZE: u32 = 20;
const MAX_SUMMARY_CHARS: usize = 60;

#[derive(Debug, Args)]
#[command(
    after_help = "Example:\n  hestia server content search survival permissions\n  \
                  hestia server content search survival --sort updated --category economy\n  \
                  hestia server content search survival terrain --kind datapack"
)]
pub struct Search {
    #[command(flatten)]
    scope: ScopeArgs,
    #[arg(help = "Text to search for, omit to list everything that fits")]
    text: Vec<String>,
    #[arg(long, value_enum, default_value_t = Order::Relevance, help = "Order of the results")]
    sort: Order,
    #[arg(
        long = "category",
        value_name = "CATEGORY",
        help = "Category to search in, one of those `hestia server content categories` lists, can be repeated"
    )]
    categories: Vec<String>,
    #[arg(long, default_value_t = 1, help = "Page of results")]
    page: u32,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum Order {
    Relevance,
    Downloads,
    Follows,
    Newest,
    Updated,
}

impl From<Order> for Sort {
    fn from(order: Order) -> Self {
        match order {
            Order::Relevance => Self::Relevance,
            Order::Downloads => Self::Downloads,
            Order::Follows => Self::Follows,
            Order::Newest => Self::Newest,
            Order::Updated => Self::Updated,
        }
    }
}

pub async fn run(app: &App, args: Search) -> Result<(), ClientError> {
    let client = app.client()?;
    let scope = args.scope.resolve(&client).await?;
    let sort = args.sort.into();
    if !scope.provider.sorts.contains(&sort) {
        usage_error(format_args!(
            "{} can't sort its results that way",
            scope.provider.name
        ));
    }
    let query = SearchQuery {
        categories: categories::pick(&client, &scope, &args.categories).await?,
        provider: scope.provider.id,
        kinds: vec![scope.kind],
        text: args.text.join(" "),
        target: scope.target,
        sort,
        environment: Some(Environment::Server),
        page: Page {
            page: args.page,
            page_size: PAGE_SIZE,
        },
    };
    let found = client.send(&SearchCatalog {}, &query).await?;
    app.output.show(&found, |found| {
        Table::new(
            ["PROJECT", "NAME", "DOWNLOADS", "SUMMARY"],
            found.data.iter().map(|project| {
                [
                    project.reference.clone(),
                    project.title.clone(),
                    project.downloads.to_string(),
                    shorten(&project.summary),
                ]
            }),
        )
    })?;
    let pages = found.pagination.total_pages;
    if found.data.is_empty() {
        app.output.note("Nothing found");
    } else if pages > 1 {
        app.output
            .note(format_args!("Page {} of {pages}", found.pagination.page));
    }
    Ok(())
}

fn shorten(summary: &str) -> String {
    let line = summary.split_whitespace().collect::<Vec<_>>().join(" ");
    match line.char_indices().nth(MAX_SUMMARY_CHARS) {
        Some((end, _)) => format!("{}...", line[..end].trim_end()),
        None => line,
    }
}
