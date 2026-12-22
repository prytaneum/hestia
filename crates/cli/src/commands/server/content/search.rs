use api::content::SearchContent;
use clap::Args;
use client::ClientError;

use super::Kind;
use super::add::{CURSEFORGE, DEFAULT_PROVIDER};
use crate::app::App;
use crate::ui::Table;

const PAGE_SIZE: u32 = 20;
const MAX_SUMMARY_CHARS: usize = 60;

#[derive(Debug, Args)]
#[command(
    after_help = "Example:\n  hestia server content search survival permissions\n  \
                  hestia server content search survival terrain --kind datapack"
)]
pub struct Search {
    #[arg(help = "Server name or id")]
    server: String,
    #[arg(help = "Text to search for, omit to list the most popular")]
    text: Vec<String>,
    #[arg(
        long,
        help = "Kind of content [default: what the server's software loads]"
    )]
    kind: Option<Kind>,
    #[arg(long, default_value = DEFAULT_PROVIDER, help = "Where to search: modrinth or curseforge")]
    provider: String,
    #[arg(long, default_value_t = 1, help = "Page of results")]
    page: u32,
}

pub async fn run(app: &App, args: Search) -> Result<(), ClientError> {
    let route = SearchContent {
        server: args.server,
        provider: args.provider,
        kind: args.kind.map(Into::into),
        text: args.text.join(" "),
        page: args.page,
        page_size: PAGE_SIZE,
    };
    let found = app.client()?.send(&route, &()).await?;
    app.output.show(&found, |found| {
        Table::new(
            ["PROJECT", "NAME", "DOWNLOADS", "SUMMARY"],
            found.data.iter().map(|project| {
                [
                    if project.provider == CURSEFORGE {
                        project.id.clone()
                    } else {
                        project.slug.clone()
                    },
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
