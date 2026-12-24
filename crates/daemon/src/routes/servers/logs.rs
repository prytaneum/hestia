use api::servers::{ListLogFiles, LogFile, LogKind, LogText, MarkedLine, ReadLogFile};
use minecraft::server as domain;

use super::console::mark;
use crate::error::ApiError;
use crate::middleware::Access;
use crate::router::{Ctx, Routes};

pub fn register(routes: &mut Routes) {
    routes.add(Access::Paired, list).add(Access::Paired, read);
}

async fn list(
    ctx: Ctx,
    ListLogFiles { server }: ListLogFiles,
    (): (),
) -> Result<Vec<LogFile>, ApiError> {
    let files = ctx.state.servers().log_files(&server).await?;
    Ok(files
        .into_iter()
        .map(|file| LogFile {
            path: file.path,
            kind: match file.kind {
                domain::LogKind::Log => LogKind::Log,
                domain::LogKind::Crash => LogKind::Crash,
            },
            at: file.at,
            size: file.size,
            cause: file.cause,
        })
        .collect())
}

async fn read(
    ctx: Ctx,
    ReadLogFile { server, path }: ReadLogFile,
    (): (),
) -> Result<LogText, ApiError> {
    let domain::LogText { lines, truncated } = ctx.state.servers().log_text(&server, &path).await?;
    Ok(LogText {
        lines: lines
            .into_iter()
            .map(|line| MarkedLine {
                text: line.text,
                mark: line.mark.map(mark),
            })
            .collect(),
        truncated,
    })
}
