//! Masking credentials out of a supervised process's argv.
//!
//! The game takes its token no way but the command line, so the exposure is
//! already there for anything reading the process table. What this prevents is
//! that exposure outliving the session or travelling past it.

/// The argv flags whose *following* token is a credential.
const SECRET_FLAGS: &[&str] = &["--accessToken", "--session"];

const MASK: &str = "<redacted>";

/// `args` with every credential replaced by a fixed mask.
pub fn redact(args: &[String]) -> Vec<String> {
    let mut out = Vec::with_capacity(args.len());
    let mut mask_next = false;
    for arg in args {
        if std::mem::replace(&mut mask_next, false) {
            out.push(MASK.to_string());
            continue;
        }
        mask_next = SECRET_FLAGS.contains(&arg.as_str());
        out.push(arg.clone());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_token_after_a_credential_flag_is_masked() {
        let args = |raw: &str| raw.split(' ').map(str::to_string).collect::<Vec<_>>();
        for (given, masked) in [
            (
                "--username a --accessToken ey.jwt --session ey.other --versionType release",
                "--username a --accessToken <redacted> --session <redacted> --versionType release",
            ),
            ("-cp a.jar --accessToken", "-cp a.jar --accessToken"),
            (
                "--accessToken --session real",
                "--accessToken <redacted> real",
            ),
        ] {
            assert_eq!(redact(&args(given)), args(masked));
        }
    }
}
