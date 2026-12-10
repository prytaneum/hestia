use crate::{job_id, IpcError, Session};

pub struct Java<'a> {
    pub(crate) session: &'a Session,
}

impl Java<'_> {
    pub async fn releases(&self) -> Result<Vec<proto::game::JavaRelease>, IpcError> {
        self.session
            .call::<proto::game::JavaReleases>(&proto::Empty {})
            .await
    }

    pub async fn list(&self) -> Result<Vec<proto::game::JavaRuntime>, IpcError> {
        self.session
            .call::<proto::game::JavaList>(&proto::Empty {})
            .await
    }

    pub async fn uninstall(&self, major: i32) -> Result<(), IpcError> {
        let params = proto::game::JavaUninstallParams { major };
        self.session
            .call::<proto::game::JavaUninstall>(&params)
            .await?;
        Ok(())
    }

    /// Install a runtime, blocking until the daemon reports done or error and
    /// forwarding each progress event to `on_progress`. Returns the registered
    /// runtime and whether it was already installed.
    ///
    /// `provider` names the Java provider to resolve from; `None` follows the
    /// `java.provider` setting.
    ///
    /// `id` is the caller's job id — pass one to be able to cancel this install
    /// (`Jobs::cancel`); empty generates one, which is fine for a caller
    /// that will never cancel.
    pub async fn install(
        &self,
        major: i32,
        force: bool,
        provider: Option<&str>,
        id: &str,
        on_progress: impl Fn(&proto::game::JavaInstallProgress) + Send + Sync + 'static,
    ) -> Result<(proto::game::JavaRuntime, bool), IpcError> {
        use proto::game::{JavaInstall, JavaInstallParams};

        let id = match id.is_empty() {
            true => job_id("java-install"),
            false => id.to_string(),
        };
        let params = JavaInstallParams {
            major,
            id: id.clone(),
            force,
            provider: provider.map(str::to_string),
        };
        let done = self
            .session
            .run_job::<JavaInstall>(&id, &params, on_progress)
            .await?;
        Ok((done.runtime, done.already_installed))
    }
}
