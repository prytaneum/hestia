use crate::process::LaunchSpec;

const GAME: &str = "net.minecraft.client.main.Main";
const PROGRAM: &str = "javaw.exe";

pub(crate) fn make_detectable(spec: &mut LaunchSpec) -> bool {
    let program = spec.program.with_file_name(PROGRAM);
    if !cfg!(windows) || !program.is_file() {
        return false;
    }
    spec.program = program;
    if !spec.args.iter().any(|argument| argument.contains(GAME)) {
        spec.args.insert(0, format!("-Dhestia.game= {GAME} "));
    }
    true
}
