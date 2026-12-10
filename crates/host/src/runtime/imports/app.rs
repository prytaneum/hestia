use crate::runtime::bindings::hestia::kernel::app;
use crate::runtime::state::State;

impl app::Host for State {
    async fn info(&mut self) -> app::AppInfo {
        app::AppInfo {
            name: common::app::NAME.to_owned(),
            version: common::app::VERSION.to_owned(),
            channel: common::app::CHANNEL.to_owned(),
            os: std::env::consts::OS.to_owned(),
            arch: std::env::consts::ARCH.to_owned(),
            online: self.online,
        }
    }
}
