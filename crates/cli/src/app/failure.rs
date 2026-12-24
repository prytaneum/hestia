use std::io::ErrorKind;
use std::process::ExitCode;

use api::protocol::Endpoint;
use client::{ClientError, LocalDaemon};
use serde_json::json;

use super::App;

const REMOTE_HOST: &str = "tcp://0.0.0.0:7420";
const CONNECT_ELSEWHERE: &str = "install Hestia Server here, or connect to another computer: run \
     `hestia pair` there and the command it prints here";

impl App {
    pub fn fail(&self, error: &ClientError) -> ExitCode {
        let (message, hint) = if self.own_daemon_is_down(error) {
            if LocalDaemon::new(&self.store).is_installed() {
                (
                    "hestiad is not running".to_owned(),
                    Some("start it with `hestia daemon start`".to_owned()),
                )
            } else {
                (
                    "hestiad is not installed on this computer".to_owned(),
                    Some(CONNECT_ELSEWHERE.to_owned()),
                )
            }
        } else {
            (error.to_string(), self.hint(error))
        };
        self.output.fail(error, &message, hint.as_deref())
    }

    fn hint(&self, error: &ClientError) -> Option<String> {
        let hint = match error {
            ClientError::DaemonNotInstalled => CONNECT_ELSEWHERE,
            ClientError::DaemonBinaryMissing(_) => {
                "choose another with `hestia daemon binary <PATH>`, or find it automatically with \
                 `hestia daemon binary --reset`"
            }
            ClientError::UnknownContext(_) => "list the contexts with `hestia context ls`",
            ClientError::Daemon { payload, .. } => match payload.code.as_str() {
                "daemon.unknown_client" => "list the clients with `hestia client ls`",
                "server.unknown_server" => "list the servers with `hestia server ls`",
                "server.running" => "stop it with `hestia server stop`",
                "server.not_running" => "start it with `hestia server start`",
                "server.port_in_use" => {
                    "stop what uses it, or move the server with `hestia server edit --port`"
                }
                "server.file_not_found" => "list the files with `hestia server files ls`",
                "server.unknown_backup" => "list the backups with `hestia server backup ls`",
                "server.unknown_task" => "list the tasks with `hestia server schedule ls`",
                "server.player_offline" => "see who is on with `hestia server player ls --online`",
                "server.not_applied" => "read its output with `hestia server logs`",
                "server.managed_property" => "change the ports with `hestia server edit --port`",
                "server.port_taken" => {
                    "choose another port, or move the other one with `hestia server edit --port`"
                }
                "server.unknown_software_version" => {
                    "list the versions with `hestia server versions`"
                }
                "server.crashed" => "read its output with `hestia server logs`",
                "content.missing_key" => "set one with `hestia content key set <provider>`",
                "content.no_compatible_version" => {
                    "find what fits with `hestia server content search`"
                }
                "daemon.local_only" => "run this command on the computer that hosts the daemon",
                "daemon.remote_disabled" => return self.enable_remote(),
                _ => return None,
            },
            _ => return None,
        };
        Some(hint.to_owned())
    }

    fn own_daemon_is_down(&self, error: &ClientError) -> bool {
        let ClientError::Unreachable { endpoint, source } = error else {
            return false;
        };
        matches!(
            source.kind(),
            ErrorKind::NotFound | ErrorKind::ConnectionRefused
        ) && self
            .own_endpoint()
            .is_some_and(|own| own.to_string() == *endpoint)
    }

    fn own_endpoint(&self) -> Option<Endpoint> {
        let endpoint = self.store.local().ok()?.endpoint;
        (Endpoint::system().as_ref() != Some(&endpoint)).then_some(endpoint)
    }

    fn enable_remote(&self) -> Option<String> {
        let endpoint = self.context().ok()?.endpoint;
        if self.own_endpoint().as_ref() != Some(&endpoint) {
            return Some(format!(
                "restart that hestiad with `-H {endpoint} -H {REMOTE_HOST}`"
            ));
        }
        Some(format!(
            "to accept remote clients, write this to {}\n\n  {}\n\n\
             then run `hestia daemon stop` and `hestia daemon start`",
            self.store.daemon_config_file().ok()?.display(),
            json!({ "hosts": [endpoint, REMOTE_HOST] })
        ))
    }
}
