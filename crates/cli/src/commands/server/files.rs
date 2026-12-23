use std::path::PathBuf;

use api::files::{
    CreateFolder, FileEntry, FileTarget, ListFiles, MoveFile, ReadFile, RemoveFile, WriteFile,
};
use clap::Subcommand;
use client::ClientError;

use super::transfer::{download, upload};
use crate::app::App;
use crate::ui::{Confirm, Table, bytes, date, usage_error};

#[derive(Debug, Subcommand)]
pub enum FilesCommand {
    #[command(visible_alias = "list", about = "List a folder of a server")]
    Ls {
        #[arg(help = "Server name or id")]
        server: String,
        #[arg(
            default_value = "",
            hide_default_value = true,
            help = "Folder to list [default: the server's own]"
        )]
        path: String,
    },
    #[command(about = "Download a file, or a folder as a .zip")]
    Get {
        #[arg(help = "Server name or id")]
        server: String,
        #[arg(help = "File or folder on the server, such as config/voicechat.json")]
        path: String,
        #[arg(help = "Where to save it [default: the current folder]")]
        target: Option<PathBuf>,
    },
    #[command(about = "Upload a file, replacing the one on the server")]
    Put {
        #[arg(help = "Server name or id")]
        server: String,
        #[arg(help = "Local file")]
        file: PathBuf,
        #[arg(help = "File on the server [default: the file's name in the server's folder]")]
        path: Option<String>,
    },
    #[command(about = "Create a folder")]
    Mkdir {
        #[arg(help = "Server name or id")]
        server: String,
        #[arg(help = "Folder on the server")]
        path: String,
    },
    #[command(about = "Move or rename a file or folder")]
    Mv {
        #[arg(help = "Server name or id")]
        server: String,
        #[arg(help = "File or folder on the server")]
        path: String,
        #[arg(help = "Its new path")]
        to: String,
    },
    #[command(visible_alias = "remove", about = "Remove a file or folder")]
    Rm {
        #[arg(help = "Server name or id")]
        server: String,
        #[arg(help = "File or folder on the server")]
        path: String,
        #[command(flatten)]
        confirm: Confirm,
    },
}

impl FilesCommand {
    pub async fn run(self, app: &App) -> Result<(), ClientError> {
        let client = app.client()?;
        match self {
            Self::Ls { server, path } => {
                let files = client.send(&ListFiles { server, path }, &()).await?;
                app.output.show(&files, |files| table(files))
            }
            Self::Get {
                server,
                path,
                target,
            } => {
                let (parent, name) = path
                    .trim_end_matches('/')
                    .rsplit_once('/')
                    .unwrap_or(("", path.trim_end_matches('/')));
                let siblings = ListFiles {
                    server: server.clone(),
                    path: parent.to_owned(),
                };
                let siblings = client.send(&siblings, &()).await?;
                let Some(entry) = siblings.into_iter().find(|entry| entry.name == name) else {
                    usage_error(format_args!("{server} has no file {path}"));
                };
                let target = target.unwrap_or_else(|| {
                    PathBuf::from(if entry.directory {
                        format!("{name}.zip")
                    } else {
                        entry.name
                    })
                });
                download(app, &client, &ReadFile { server, path }, &target).await
            }
            Self::Put { server, file, path } => {
                let route = |name| WriteFile {
                    server,
                    path: path.unwrap_or(name),
                };
                upload(app, &client, &file, route).await?;
                app.output.note(format_args!("Uploaded {}", file.display()));
                Ok(())
            }
            Self::Mkdir { server, path } => client.send(&CreateFolder { server, path }, &()).await,
            Self::Mv { server, path, to } => {
                client
                    .send(&MoveFile { server, path }, &FileTarget { to })
                    .await
            }
            Self::Rm {
                server,
                path,
                confirm,
            } => {
                confirm.ask(format_args!(
                    "Remove {path} from {server}? This cannot be undone."
                ));
                let note = format!("Removed {path}");
                client.send(&RemoveFile { server, path }, &()).await?;
                app.output.note(note);
                Ok(())
            }
        }
    }
}

fn table(files: &[FileEntry]) -> Table<3> {
    Table::new(
        ["NAME", "SIZE", "MODIFIED"],
        files.iter().map(|file| {
            [
                if file.directory {
                    format!("{}/", file.name)
                } else {
                    file.name.clone()
                },
                if file.directory {
                    "-".to_owned()
                } else {
                    bytes(file.size)
                },
                file.modified.map_or_else(|| "-".to_owned(), date),
            ]
        }),
    )
}
