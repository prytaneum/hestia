//! Turns a resolved profile plus materialised paths into the JVM invocation:
//! classpath assembly and Mojang `${placeholder}` substitution. Pure functions —
//! spawning is the daemon supervisor's job.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use proto::instance::QuickPlay;

use super::profile::{InstanceProfile, ServerJar, ServerLaunch};
use super::rules::host_os;
use crate::jvm::{heap_fits, JavaSettings};

// Mojang's rule vocabulary spells the classpath separator per-OS; keep ours in
// lockstep with the JVM's.
pub(crate) const CLASSPATH_SEPARATOR: &str = if cfg!(windows) { ";" } else { ":" };

/// A ready-to-spawn process: program + args + working directory + environment.
#[derive(Debug, Clone)]
pub struct LaunchPlan {
    pub program: PathBuf,
    pub args: Vec<String>,
    pub cwd: PathBuf,
    pub env: Vec<(String, String)>,
    /// Where the JVM options in `args` end; `None` for a plan with no JVM.
    jvm_end: Option<usize>,
}

impl LaunchPlan {
    /// Runs the command through `wrappers`, the first outermost.
    pub fn wrap(&mut self, wrappers: Vec<Wrapper>) {
        for wrapper in wrappers.into_iter().rev() {
            self.jvm_end = None;
            let inner = std::mem::replace(&mut self.program, wrapper.program);
            let mut args = wrapper.args;
            args.push(inner.to_string_lossy().into_owned());
            args.append(&mut self.args);
            self.args = args;
        }
    }

    /// Applies a launch hook's JVM arguments and wrappers. The heap is checked
    /// here, where the machine's memory is known; the hooks' arguments are one
    /// list, so one that breaks it drops them all.
    pub fn adjust(&mut self, jvm: Vec<String>, wrappers: Vec<Wrapper>) {
        if !jvm.is_empty() {
            let (kept, kept_end) = (self.args.clone(), self.jvm_end);
            self.extend(jvm, Vec::new());
            if self
                .jvm_end
                .is_some_and(|end| !heap_fits(&self.args[..end]))
            {
                tracing::warn!("a launch hook's JVM arguments leave an impossible heap; dropped");
                (self.args, self.jvm_end) = (kept, kept_end);
            }
        }
        self.wrap(wrappers);
    }

    /// Adds `jvm` ahead of every other JVM option, and `game` at the end. The
    /// JVM honours the last occurrence of an option, so the user's flags and
    /// the launcher's own always win over these. Does nothing to the JVM
    /// section of a plan that has none.
    pub fn extend(&mut self, jvm: Vec<String>, game: Vec<String>) {
        match self.jvm_end.as_mut() {
            Some(end) => {
                *end += jvm.len();
                self.args.splice(0..0, jvm);
            }
            None if !jvm.is_empty() => {
                tracing::warn!("the plan has no JVM options section; JVM options not added")
            }
            None => {}
        }
        self.args.extend(game);
    }
}

pub struct Wrapper {
    pub program: PathBuf,
    pub args: Vec<String>,
}

/// The signed-in identity substituted into the client's auth placeholders.
pub struct LaunchAccount {
    pub name: String,
    pub uuid: String,
    pub access_token: String,
}

/// The token an offline launch runs on. Deliberately not a real one: the game
/// opens singleplayer with it and is refused by every authenticated service,
/// which is exactly the entitlement an unverified session should have.
pub const OFFLINE_TOKEN: &str = "0";

/// Where the materialised instance pieces live.
pub struct InstancePaths<'a> {
    pub game_dir: &'a Path,
    pub natives_dir: &'a Path,
    pub client_jar: &'a Path,
    pub libraries_root: &'a Path,
    pub assets_root: &'a Path,
    /// What `${game_assets}` resolves to: the mirrored tree for a legacy index
    /// (`materialize::ensure_assets`), otherwise `assets_root`.
    pub game_assets: &'a Path,
    /// A per-session Log4j2 config (`crate::minecraft::log4j`) redirecting the
    /// game's own log to a private file; `None` keeps the version's default
    /// (`logs/latest.log`).
    pub log_config: Option<&'a Path>,
    /// Where the game reports what the session joins
    /// (`crate::minecraft::quickplay`); `None` for a client too old to.
    pub quick_play_log: Option<&'a Path>,
}

/// The Java server invocation, run from the server's data directory: `-jar
/// <jar> nogui`, or `@<args file> nogui` for a flavor whose install generates
/// one.
pub fn server_plan(
    jar: &ServerJar,
    launch: &ServerLaunch,
    java: &Path,
    dir: &Path,
    settings: &JavaSettings,
) -> LaunchPlan {
    server_invocation(jar, launch, java, Path::new(""), dir, settings)
}

/// A native server: its executable, run from the data directory with its own
/// environment.
pub fn native_plan(executable: &str, env: &[(String, String)], dir: &Path) -> LaunchPlan {
    LaunchPlan {
        program: dir.join(executable),
        args: Vec::new(),
        cwd: dir.to_path_buf(),
        env: env.to_vec(),
        jvm_end: None,
    }
}

/// The same invocation, but with every artifact named relative to `artifacts`
/// and run from `cwd` — how the schema-generation run boots the server in a
/// throwaway directory instead of the game's own data dir.
///
/// A generated argument file is deliberately **not** used here: it names its
/// libraries relative to the launch directory, so it only resolves from the data
/// dir, and a loader that reads it gates on the EULA before writing any
/// properties. The profile's primary artifact is the vanilla server jar for
/// exactly this game version, which is what the key set describes.
pub fn server_schema_plan(
    jar: &ServerJar,
    java: &Path,
    artifacts: &Path,
    cwd: &Path,
    settings: &JavaSettings,
) -> LaunchPlan {
    server_invocation(jar, &ServerLaunch::Jar, java, artifacts, cwd, settings)
}

fn server_invocation(
    jar: &ServerJar,
    launch: &ServerLaunch,
    java: &Path,
    artifacts: &Path,
    cwd: &Path,
    settings: &JavaSettings,
) -> LaunchPlan {
    let mut args = settings.flags();
    let jvm_end = args.len();
    match launch {
        ServerLaunch::ArgsFile(file) => {
            // The file names its libraries relative to the launch directory, so it
            // is passed relative too and never resolved against `artifacts`.
            args.push(format!("@{}", file.for_os(host_os())));
        }
        ServerLaunch::Jar => {
            args.push("-jar".to_string());
            args.push(join_str(artifacts, jar.filename()));
        }
    }
    args.push("nogui".to_string());
    LaunchPlan {
        program: java.to_path_buf(),
        args,
        cwd: cwd.to_path_buf(),
        env: Vec::new(),
        jvm_end: Some(jvm_end),
    }
}

/// The first release that understands the Quick Play arguments (1.20, snapshot
/// 23w14a). An older client parses them as unknown options and opens to the
/// title screen instead, so a launch that asked to join something is refused
/// rather than quietly ignored.
pub const QUICK_PLAY_SINCE: (u64, u64, u64) = (1, 20, 0);

/// Whether `game_version` takes the Quick Play arguments. A version that does
/// not parse as a release triple — a snapshot, an April Fools' build — answers
/// no: it may well support them, but nothing here can tell, and refusing is the
/// answer that cannot silently drop the player at the title screen.
pub fn supports_quick_play(game_version: &str) -> bool {
    crate::version::parse(game_version).is_some_and(|v| v >= QUICK_PLAY_SINCE)
}

/// The client invocation: substituted JVM args, the main class, then
/// substituted game args, run from the instance's game directory. `quick_play`
/// appends the join-on-start argument; the caller has already checked the
/// version takes it.
pub fn instance_plan(
    profile: &InstanceProfile,
    java: &Path,
    paths: &InstancePaths<'_>,
    account: &LaunchAccount,
    settings: &JavaSettings,
    quick_play: Option<&QuickPlay>,
) -> LaunchPlan {
    let classpath = build_classpath(profile, paths);
    let vars = build_vars(profile, paths, account, classpath);

    let mut args = Vec::new();
    if profile.jvm_args.is_empty() {
        // Pre-`arguments` manifests carry no JVM section; supply what one would
        // have declared. That era's natives are unpacked, not read from a jar.
        args.push(format!(
            "-Djava.library.path={}",
            paths.natives_dir.to_string_lossy()
        ));
        args.push("-cp".to_string());
        args.push(vars["classpath"].clone());
    } else {
        args.extend(profile.jvm_args.iter().map(|a| substitute(a, &vars)));
    }
    // Per-session log routing sits in the JVM section, before the main class.
    if let Some(config) = paths.log_config {
        args.push(format!(
            "{}{}",
            super::log4j::CONFIG_PROPERTY,
            config.to_string_lossy()
        ));
        args.push(super::log4j::NO_LOOKUPS_PROPERTY.to_string());
    }
    // User flags come last in the JVM section so they win over the manifest.
    args.extend(settings.flags());
    let jvm_end = args.len();
    args.push(profile.main_class.clone());
    args.extend(profile.game_args.iter().map(|a| substitute(a, &vars)));
    // The manifest declares these behind feature rules, which resolve to
    // nothing here (see `rules::allow`), so the pair is appended directly.
    if let Some(log) = paths.quick_play_log {
        args.push(super::quickplay::ARGUMENT.to_string());
        args.push(log.to_string_lossy().into_owned());
    }
    if let Some(quick_play) = quick_play {
        let (flag, target) = match quick_play {
            QuickPlay::World(folder) => ("--quickPlaySingleplayer", folder),
            QuickPlay::Server(address) => ("--quickPlayMultiplayer", address),
            QuickPlay::Realm(id) => ("--quickPlayRealms", id),
        };
        args.push(flag.to_string());
        args.push(target.clone());
    }

    LaunchPlan {
        program: java.to_path_buf(),
        args,
        cwd: paths.game_dir.to_path_buf(),
        env: Vec::new(),
        jvm_end: Some(jvm_end),
    }
}

fn build_classpath(profile: &InstanceProfile, paths: &InstancePaths<'_>) -> String {
    let mut entries: Vec<String> = Vec::new();
    for library in profile.libraries.iter().filter(|library| library.classpath) {
        push_unique(&mut entries, join_str(paths.libraries_root, &library.path));
    }
    entries.push(paths.client_jar.to_string_lossy().into_owned());
    entries.join(CLASSPATH_SEPARATOR)
}

fn build_vars(
    profile: &InstanceProfile,
    paths: &InstancePaths<'_>,
    account: &LaunchAccount,
    classpath: String,
) -> HashMap<&'static str, String> {
    let path_str = |p: &Path| p.to_string_lossy().into_owned();
    HashMap::from([
        ("classpath", classpath),
        // A modloader that boots off the module path (NeoForge's
        // BootstrapLauncher) names its jars by these rather than by the
        // classpath. An unknown placeholder substitutes to empty, so omitting
        // them would silently produce a broken `-p` argument.
        ("library_directory", path_str(paths.libraries_root)),
        ("classpath_separator", CLASSPATH_SEPARATOR.to_string()),
        ("natives_directory", path_str(paths.natives_dir)),
        ("game_directory", path_str(paths.game_dir)),
        ("assets_root", path_str(paths.assets_root)),
        ("game_assets", path_str(paths.game_assets)),
        ("assets_index_name", profile.asset_index.id.clone()),
        ("version_name", profile.game_version.clone()),
        ("version_type", "release".to_string()),
        ("launcher_name", common::app::NAME.to_string()),
        ("launcher_version", common::app::VERSION.to_string()),
        ("auth_player_name", account.name.clone()),
        ("auth_uuid", account.uuid.clone()),
        ("auth_access_token", account.access_token.clone()),
        ("auth_session", account.access_token.clone()),
        ("user_type", "msa".to_string()),
        ("user_properties", "{}".to_string()),
        ("clientid", String::new()),
        ("auth_xuid", String::new()),
    ])
}

/// Replace every `${key}` with its variable; an unknown key becomes empty (and
/// is logged) rather than leaking the placeholder to the JVM.
fn substitute(arg: &str, vars: &HashMap<&'static str, String>) -> String {
    let mut out = String::with_capacity(arg.len());
    let mut rest = arg;
    while let Some(start) = rest.find("${") {
        out.push_str(&rest[..start]);
        let after = &rest[start + 2..];
        match after.find('}') {
            Some(end) => {
                let key = &after[..end];
                match vars.get(key) {
                    Some(value) => out.push_str(value),
                    None => tracing::debug!(key, "unknown launch placeholder"),
                }
                rest = &after[end + 1..];
            }
            None => {
                out.push_str(&rest[start..]);
                rest = "";
            }
        }
    }
    out.push_str(rest);
    out
}

fn join_str(root: &Path, relative: &str) -> String {
    root.join(relative).to_string_lossy().into_owned()
}

fn push_unique(entries: &mut Vec<String>, entry: String) {
    if !entries.contains(&entry) {
        entries.push(entry);
    }
}

#[cfg(test)]
mod tests {
    use proto::minecraft::Artifact;

    use super::super::profile::{ArgsFile, AssetIndex, Library, OsArgsFile, ServerJar};
    use super::*;

    fn account() -> LaunchAccount {
        LaunchAccount {
            name: "Steve".into(),
            uuid: "uuid-1".into(),
            access_token: "token-1".into(),
        }
    }

    fn server_jar(filename: &str) -> ServerJar {
        ServerJar::Built {
            filename: filename.into(),
        }
    }

    fn library(path: &str) -> Library {
        Library {
            name: path.to_string(),
            path: path.to_string(),
            artifact: Artifact::default(),
            ..Library::default()
        }
    }

    #[test]
    fn wrappers_nest_with_the_first_outermost() {
        let mut plan = LaunchPlan {
            program: PathBuf::from("java"),
            args: vec!["-jar".into()],
            cwd: PathBuf::new(),
            env: Vec::new(),
            jvm_end: None,
        };
        plan.wrap(vec![
            Wrapper {
                program: PathBuf::from("gamemoderun"),
                args: Vec::new(),
            },
            Wrapper {
                program: PathBuf::from("mangohud"),
                args: vec!["--dlsym".into()],
            },
        ]);
        assert_eq!(plan.program, PathBuf::from("gamemoderun"));
        assert_eq!(plan.args, ["mangohud", "--dlsym", "java", "-jar"]);
    }

    #[test]
    fn a_launch_hook_adjusts_the_command_unless_it_leaves_an_impossible_heap() {
        let plan = || LaunchPlan {
            program: PathBuf::from("java"),
            args: vec!["-Xmx2G".into(), "Main".into(), "--demo".into()],
            cwd: PathBuf::new(),
            env: Vec::new(),
            jvm_end: Some(1),
        };
        let wrapper = || {
            vec![Wrapper {
                program: PathBuf::from("wrap"),
                args: Vec::new(),
            }]
        };

        let mut accepted = plan();
        accepted.adjust(vec!["-XX:MaxGCPauseMillis=50".into()], wrapper());
        assert_eq!(
            accepted.args,
            [
                "java",
                "-XX:MaxGCPauseMillis=50",
                "-Xmx2G",
                "Main",
                "--demo"
            ]
        );
        assert_eq!(accepted.program, PathBuf::from("wrap"));

        let mut refused = plan();
        refused.adjust(vec!["-Xms8G".into()], wrapper());
        assert_eq!(refused.args, ["java", "-Xmx2G", "Main", "--demo"]);
        assert_eq!(refused.program, PathBuf::from("wrap"));
    }

    #[test]
    fn substitute_replaces_known_and_drops_unknown() {
        let vars = HashMap::from([("version_name", "1.21.1".to_string())]);
        assert_eq!(
            substitute("--version=${version_name}", &vars),
            "--version=1.21.1"
        );
        assert_eq!(substitute("${unknown_key}", &vars), "");
        assert_eq!(substitute("${broken", &vars), "${broken");
        assert_eq!(substitute("plain", &vars), "plain");
    }

    #[test]
    fn an_args_file_replaces_the_jar_invocation() {
        let launch = ServerLaunch::ArgsFile(ArgsFile {
            path: "libraries/net/neoforged/neoforge/21.1.244/unix_args.txt".into(),
            alternatives: vec![OsArgsFile {
                os: "plan9".into(),
                path: "libraries/net/neoforged/neoforge/21.1.244/plan9_args.txt".into(),
            }],
        });
        let plan = server_plan(
            &server_jar("server.jar"),
            &launch,
            Path::new("/java"),
            Path::new("/srv"),
            &JavaSettings::default(),
        );
        assert_eq!(
            plan.args,
            [
                "@libraries/net/neoforged/neoforge/21.1.244/unix_args.txt",
                "nogui"
            ],
            "the file is passed relative — it names its own libraries that way"
        );
    }

    #[test]
    fn the_schema_run_ignores_the_args_file() {
        let plan = server_schema_plan(
            &server_jar("server.jar"),
            Path::new("/java"),
            Path::new("/srv/data"),
            Path::new("/srv/.schema"),
            &JavaSettings::default(),
        );
        assert_eq!(
            plan.args,
            [
                "-jar",
                &join_str(Path::new("/srv/data"), "server.jar"),
                "nogui"
            ],
            "the relative args file cannot resolve from the scratch dir, and its \
             loader gates on the EULA before writing properties"
        );
        assert_eq!(plan.cwd, Path::new("/srv/.schema"));
    }

    #[test]
    fn instance_plan_substitutes_and_orders_sections() {
        let profile = InstanceProfile {
            game_version: "1.21.1".into(),
            client: Artifact::default(),
            libraries: vec![library("a/b.jar")],
            asset_index: AssetIndex {
                id: "17".into(),
                ..Default::default()
            },
            main_class: "net.minecraft.client.main.Main".into(),
            jvm_args: vec!["-cp".into(), "${classpath}".into()],
            game_args: vec!["--username".into(), "${auth_player_name}".into()],
            ..Default::default()
        };
        let paths = InstancePaths {
            game_dir: Path::new("/inst"),
            natives_dir: Path::new("/inst/natives"),
            client_jar: Path::new("/versions/1.21.1/client.jar"),
            libraries_root: Path::new("/libraries"),
            assets_root: Path::new("/assets"),
            game_assets: Path::new("/assets"),
            log_config: None,
            quick_play_log: None,
        };
        let plan = instance_plan(
            &profile,
            Path::new("java"),
            &paths,
            &account(),
            &JavaSettings::default(),
            None,
        );
        let main_at = plan
            .args
            .iter()
            .position(|a| a == "net.minecraft.client.main.Main")
            .expect("main class present");
        assert!(plan.args[..main_at]
            .iter()
            .any(|a| a.contains("client.jar")));
        assert_eq!(plan.args[main_at + 1..], ["--username", "Steve"]);
        assert_eq!(plan.cwd, Path::new("/inst"));
    }

    #[test]
    fn instance_plan_appends_the_quick_play_target_after_the_game_args() {
        let profile = InstanceProfile {
            client: Artifact::default(),
            main_class: "net.minecraft.client.main.Main".into(),
            jvm_args: vec!["-cp".into(), "${classpath}".into()],
            game_args: vec!["--username".into(), "${auth_player_name}".into()],
            ..Default::default()
        };
        let paths = InstancePaths {
            game_dir: Path::new("/inst"),
            natives_dir: Path::new("/inst/natives"),
            client_jar: Path::new("/versions/client.jar"),
            libraries_root: Path::new("/libraries"),
            assets_root: Path::new("/assets"),
            game_assets: Path::new("/assets"),
            log_config: None,
            quick_play_log: None,
        };
        let plan_for = |target: QuickPlay| {
            instance_plan(
                &profile,
                Path::new("java"),
                &paths,
                &account(),
                &JavaSettings::default(),
                Some(&target),
            )
            .args
        };

        let world = plan_for(QuickPlay::World("New World".into()));
        assert_eq!(
            world[world.len() - 4..],
            [
                "--username",
                "Steve",
                "--quickPlaySingleplayer",
                "New World"
            ],
            "the target follows the manifest's own game args"
        );
        let server = plan_for(QuickPlay::Server("smp.example.net:25566".into()));
        assert_eq!(
            server[server.len() - 2..],
            ["--quickPlayMultiplayer", "smp.example.net:25566"]
        );
        let realm = plan_for(QuickPlay::Realm("1234567".into()));
        assert_eq!(realm[realm.len() - 2..], ["--quickPlayRealms", "1234567"]);
    }

    #[test]
    fn quick_play_needs_1_20_and_a_version_it_can_read() {
        assert!(supports_quick_play("1.20"));
        assert!(supports_quick_play("1.21.1"));
        assert!(!supports_quick_play("1.19.4"));
        assert!(!supports_quick_play("1.7.10"));
        assert!(
            !supports_quick_play("23w14a"),
            "a snapshot cannot be placed, and a launch that would open the title screen instead \
             is worse than a refusal"
        );
    }

    #[test]
    fn instance_plan_injects_log_config_before_main_class() {
        let profile = InstanceProfile {
            client: Artifact::default(),
            main_class: "net.minecraft.client.main.Main".into(),
            jvm_args: vec!["-cp".into(), "${classpath}".into()],
            ..Default::default()
        };
        let log = Path::new("/inst/logs/session-2.log");
        let paths = InstancePaths {
            game_dir: Path::new("/inst"),
            natives_dir: Path::new("/inst/natives"),
            client_jar: Path::new("/versions/1.21.1/client.jar"),
            libraries_root: Path::new("/libraries"),
            assets_root: Path::new("/assets"),
            game_assets: Path::new("/assets"),
            log_config: Some(log),
            quick_play_log: None,
        };
        let plan = instance_plan(
            &profile,
            Path::new("java"),
            &paths,
            &account(),
            &JavaSettings::default(),
            None,
        );
        let main_at = plan
            .args
            .iter()
            .position(|a| a == "net.minecraft.client.main.Main")
            .expect("main class present");
        let config_at = plan
            .args
            .iter()
            .position(|a| a == "-Dlog4j.configurationFile=/inst/logs/session-2.log")
            .expect("log config arg present");
        assert!(config_at < main_at, "log config sits in the JVM section");
        assert!(plan
            .args
            .iter()
            .any(|a| a == "-Dlog4j2.formatMsgNoLookups=true"));
    }

    #[test]
    fn instance_plan_supplies_classpath_when_jvm_args_absent() {
        let profile = InstanceProfile {
            main_class: "net.minecraft.client.Minecraft".into(),
            ..Default::default()
        };
        let paths = InstancePaths {
            game_dir: Path::new("/inst"),
            natives_dir: Path::new("/inst/natives"),
            client_jar: Path::new("/versions/old/client.jar"),
            libraries_root: Path::new("/libraries"),
            assets_root: Path::new("/assets"),
            game_assets: Path::new("/assets"),
            log_config: None,
            quick_play_log: None,
        };
        let plan = instance_plan(
            &profile,
            Path::new("java"),
            &paths,
            &account(),
            &JavaSettings::default(),
            None,
        );
        assert_eq!(
            plan.args[0],
            format!(
                "-Djava.library.path={}",
                Path::new("/inst/natives").display()
            ),
            "the era with no JVM section still needs its unpacked natives found"
        );
        assert_eq!(plan.args[1], "-cp");
        assert!(plan.args[2].contains("client.jar"));
    }

    #[test]
    fn legacy_game_args_point_at_the_mirrored_asset_tree() {
        let profile = InstanceProfile {
            game_args: vec!["--assetsDir".into(), "${game_assets}".into()],
            ..Default::default()
        };
        let mirrored = Path::new("/assets/virtual/legacy");
        let paths = InstancePaths {
            game_dir: Path::new("/inst"),
            natives_dir: Path::new("/inst/natives"),
            client_jar: Path::new("/versions/old/client.jar"),
            libraries_root: Path::new("/libraries"),
            assets_root: Path::new("/assets"),
            game_assets: mirrored,
            log_config: None,
            quick_play_log: None,
        };
        let plan = instance_plan(
            &profile,
            Path::new("java"),
            &paths,
            &account(),
            &JavaSettings::default(),
            None,
        );
        assert_eq!(plan.args.last().unwrap(), &mirrored.display().to_string());
    }

    fn settings(memory: Option<&str>, jvm_args: &[&str]) -> JavaSettings {
        JavaSettings {
            memory: memory.map(str::to_string),
            jvm_args: jvm_args.iter().map(|a| a.to_string()).collect(),
        }
    }

    #[test]
    fn a_native_server_runs_its_executable_from_the_data_dir() {
        let env = [("LD_LIBRARY_PATH".to_string(), ".".to_string())];
        let plan = native_plan("bedrock_server", &env, Path::new("/srv/data"));
        assert_eq!(plan.program, Path::new("/srv/data/bedrock_server"));
        assert!(plan.args.is_empty());
        assert_eq!(plan.cwd, Path::new("/srv/data"));
        assert_eq!(plan.env, env);
    }

    #[test]
    fn server_plan_prepends_memory_and_extra_flags() {
        let plan = server_plan(
            &server_jar("server.jar"),
            &ServerLaunch::Jar,
            Path::new("java"),
            Path::new("/srv"),
            &settings(Some("4G"), &["-XX:+UseG1GC"]),
        );
        assert_eq!(
            plan.args,
            [
                "-Xms4G",
                "-Xmx4G",
                "-XX:+UseG1GC",
                "-jar",
                "server.jar",
                "nogui"
            ]
        );
    }

    #[test]
    fn a_hook_adds_its_flags_ahead_of_the_users_in_either_launch_form() {
        let args_file = ServerLaunch::ArgsFile(ArgsFile {
            path: "libraries/unix_args.txt".into(),
            alternatives: Vec::new(),
        });
        for (launch, entry) in [
            (ServerLaunch::Jar, ["-jar", "server.jar"].as_slice()),
            (args_file, ["@libraries/unix_args.txt"].as_slice()),
        ] {
            let mut plan = server_plan(
                &server_jar("server.jar"),
                &launch,
                Path::new("java"),
                Path::new("/srv"),
                &settings(Some("1G"), &["-XX:+UseG1GC"]),
            );
            plan.adjust(vec!["-XX:MaxGCPauseMillis=50".into()], Vec::new());
            let expected: Vec<&str> = [
                "-XX:MaxGCPauseMillis=50",
                "-Xms1G",
                "-Xmx1G",
                "-XX:+UseG1GC",
            ]
            .into_iter()
            .chain(entry.iter().copied())
            .chain(["nogui"])
            .collect();
            assert_eq!(plan.args, expected);
        }
    }

    #[test]
    fn instance_plan_appends_user_flags_after_manifest_jvm_args() {
        let profile = InstanceProfile {
            client: Artifact::default(),
            main_class: "net.minecraft.client.main.Main".into(),
            jvm_args: vec!["-cp".into(), "${classpath}".into()],
            ..Default::default()
        };
        let paths = InstancePaths {
            game_dir: Path::new("/inst"),
            natives_dir: Path::new("/inst/natives"),
            client_jar: Path::new("/versions/1.21.1/client.jar"),
            libraries_root: Path::new("/libraries"),
            assets_root: Path::new("/assets"),
            game_assets: Path::new("/assets"),
            log_config: None,
            quick_play_log: None,
        };
        let plan = instance_plan(
            &profile,
            Path::new("java"),
            &paths,
            &account(),
            &settings(Some("2048M"), &["-XX:+UseZGC"]),
            None,
        );
        let main_at = plan
            .args
            .iter()
            .position(|a| a == "net.minecraft.client.main.Main")
            .expect("main class present");
        // The injected flags are the three args immediately before the main
        // class, after the manifest's jvm section.
        assert_eq!(
            &plan.args[main_at - 3..main_at],
            ["-Xms2048M", "-Xmx2048M", "-XX:+UseZGC"]
                .iter()
                .map(|s| s.to_string())
                .collect::<Vec<_>>()
                .as_slice()
        );
        let cp_at = plan.args.iter().position(|a| a == "-cp").unwrap();
        assert!(cp_at < main_at - 3, "manifest jvm args precede user flags");
    }
}
