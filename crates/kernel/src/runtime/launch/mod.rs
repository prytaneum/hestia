//! A program that runs is the program that was hashed. Each platform holds the
//! verified file differently (see its module) and builds the command that runs
//! it; the caller keeps the [`Program`] alive until the process has started.

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
use linux as platform;

#[cfg(all(unix, not(target_os = "linux")))]
mod fallback;
#[cfg(all(unix, not(target_os = "linux")))]
use fallback as platform;

#[cfg(windows)]
mod windows;
#[cfg(windows)]
use windows as platform;

use std::io;
use std::path::Path;

use tokio::process::Command;

pub struct Program {
    held: platform::Held,
    path: String,
}

impl std::fmt::Debug for Program {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("Program").field(&self.path).finish()
    }
}

impl Program {
    /// Blocking: reads the program. `None` when it is not the one with `sha256`.
    pub(crate) fn verify(path: &str, sha256: &str) -> io::Result<Option<Program>> {
        let (held, digest) = platform::hold(Path::new(path))?;
        Ok((digest == sha256).then(|| Program {
            held,
            path: path.to_owned(),
        }))
    }

    /// The command that runs the verified program, with an empty environment
    /// but for what the platform cannot run without. `data` is the plugin's own
    /// directory.
    pub(crate) fn command(&self, data: &Path) -> Command {
        self.held.command(&self.path, data)
    }

    /// The verified program with the caller's environment, not the plugin's
    /// empty one. Keep `self` alive until the process has started.
    pub fn exec(&self) -> Command {
        self.held.bare(&self.path)
    }

    /// The argv entry that names this verified file in a command it was `inherit`ed into.
    pub fn argv(&self) -> String {
        self.held.argv(&self.path)
    }

    pub fn inherit(&self, command: &mut Command) {
        self.held.inherit(command);
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use std::os::unix::fs::PermissionsExt;

    use super::Program;
    use crate::grant::digest;

    #[tokio::test]
    async fn what_runs_is_what_was_hashed_even_if_the_file_changes_after() {
        let dir = tempfile::tempdir().unwrap();
        let tool = dir.path().join("tool");
        std::fs::write(&tool, "#!/bin/sh\necho original\n").unwrap();
        std::fs::set_permissions(&tool, std::fs::Permissions::from_mode(0o755)).unwrap();
        let path = tool.to_str().unwrap();

        let program = Program::verify(path, &digest(&tool).unwrap())
            .unwrap()
            .expect("the digest matches");
        std::fs::write(&tool, "#!/bin/sh\necho swapped\n").unwrap();

        let output = program.command(dir.path()).output().await.unwrap();
        assert_eq!(output.stdout, b"original\n");
        assert!(Program::verify(path, &"0".repeat(64)).unwrap().is_none());
    }

    #[tokio::test]
    async fn a_program_an_outer_one_runs_is_the_held_file_too() {
        let dir = tempfile::tempdir().unwrap();
        let held = |name: &str, body: &str| {
            let file = dir.path().join(name);
            std::fs::write(&file, body).unwrap();
            std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o755)).unwrap();
            let program = Program::verify(file.to_str().unwrap(), &digest(&file).unwrap())
                .unwrap()
                .expect("the digest matches");
            (file, program)
        };
        let (_, outer) = held("outer", "#!/bin/sh\nexec \"$@\"\n");
        let (inner_file, inner) = held("inner", "#!/bin/sh\necho original\n");
        std::fs::write(&inner_file, "#!/bin/sh\necho swapped\n").unwrap();

        let mut command = outer.exec();
        inner.inherit(&mut command);
        let output = command.arg(inner.argv()).output().await.unwrap();
        assert_eq!(output.stdout, b"original\n");
    }
}
