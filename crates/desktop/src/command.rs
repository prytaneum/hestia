use common::error::ErrorPayload;

pub type CommandResult<T> = Result<T, ErrorPayload>;
