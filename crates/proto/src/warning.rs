use std::fmt;

use serde::{Deserialize, Serialize};

/// A degraded outcome of an operation that succeeded. Anything the user should
/// know about a result goes here, not in a daemon log line. Front-ends switch
/// on `kind` exhaustively and localize from the typed fields.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum WarningInfo {
    /// This server's property keys cannot be validated, so every unmanaged key
    /// is accepted.
    PropertiesSchemaMissing { name: String },
    /// The instance's game version is older than the unit needs, so it stays
    /// local. `requires` is the version that would share it.
    SyncUnitUnsupported {
        instance: String,
        unit: crate::instance::SyncUnit,
        requires: String,
    },
    /// This launch runs on whatever the instance already had. `detail` is
    /// operational English.
    SyncUnitSkipped {
        unit: crate::instance::SyncUnit,
        detail: String,
    },
    /// Pack files the user had edited were left as they are.
    ModpackOverridesKept { count: u32, paths: Vec<String> },
    /// Client-only mods the pack's own `env` declared server-compatible.
    ModpackFilesExcluded { count: u32, files: Vec<String> },
    /// Tracked content the archive neither carried nor named a download for; its
    /// record was dropped.
    ImportContentMissing { count: u32, files: Vec<String> },
    /// A file hestia keeps could not be decoded, so it was renamed aside to
    /// `path` and its contents are back at their defaults.
    DocumentQuarantined {
        document: String,
        path: String,
        /// Operational English naming the schema problem.
        detail: String,
    },
    /// The running game holds `servers.dat` in memory and writes it back on
    /// exit, so this edit will be lost.
    ServerListInUse { instance: String, sessions: u32 },
    /// Launched offline on purpose, so the session carries no usable token.
    LaunchedOffline { account: String },
    /// Microsoft could not be reached to rotate the token, so the session runs
    /// on the stored one.
    SessionNotVerified { account: String },
    /// The server was stopped for an update and would not start again. `detail`
    /// is operational English.
    ServerNotRestarted { server: String, detail: String },
    /// Auto-update could not move these items before the launch, so the game
    /// runs on the versions already installed.
    ContentNotUpdated { count: u32, files: Vec<String> },
    /// The pack has no version built for the new game version.
    PackNotMoved {
        pack: String,
        version_number: String,
        pack_game_version: String,
        target: String,
    },
    /// A pack format's export could not carry something faithfully. `detail` is
    /// the plugin's own words.
    PackExportWarned { pack: String, detail: String },
    /// A `before-content-install` hook warned; the install went ahead. `detail`
    /// is the plugin's own words.
    ContentInstallWarned { plugin: String, detail: String },
    /// A pack's `memory` or `jvm-args` was rejected, so the new instance has the
    /// default. `setting` is the setting's key.
    PackSettingDropped {
        pack: String,
        setting: String,
        detail: String,
    },
    /// The icon a pack named could not be used.
    PackIconDropped { pack: String, detail: String },
    /// `deprecated_in` is the API version that deprecated the interface.
    PluginImportDeprecated {
        interface: String,
        deprecated_in: String,
    },
}

impl WarningInfo {
    /// What the user can do about it. Never carried on the wire: each front-end
    /// words its own from the same tag.
    pub fn hint(&self) -> String {
        use WarningInfo::*;
        match self {
            PropertiesSchemaMissing { name } => format!(
                "any key is accepted until it can be derived again, so check spelling yourself; \
                 `hestia server {name} update <version>` re-derives it"
            ),
            SyncUnitUnsupported { unit, requires, .. } => format!(
                "{unit} stays this instance's own — sharing it needs Minecraft {requires} or newer"
            ),
            SyncUnitSkipped { unit, .. } => {
                format!("check the instance's file permissions, then launch again to share {unit}")
            }
            ModpackOverridesKept { .. } => {
                "delete a file under `data/` to take the pack's version of it at the next update"
                    .to_string()
            }
            ModpackFilesExcluded { .. } => {
                "they would break a server; `config set modpack.force-include-files <name>` \
                 installs one anyway, and `modpack.default-excludes false` trusts the pack"
                    .to_string()
            }
            ImportContentMissing { .. } => {
                "install them again from a source (`mod add <name>`) if you still want them"
                    .to_string()
            }
            ContentNotUpdated { .. } => {
                "update them yourself from the entry's content list to see why, or hold one to \
                 keep it where it is"
                    .to_string()
            }
            ServerListInUse { .. } => {
                "close the game, then make the change again — or add the server from the in-game \
                 multiplayer screen instead"
                    .to_string()
            }
            LaunchedOffline { .. } | SessionNotVerified { .. } => {
                "singleplayer works as usual; launch again once you are back online to play \
                 multiplayer"
                    .to_string()
            }
            ServerNotRestarted { server, .. } => {
                format!("start it yourself once the cause is fixed: `hestia start {server}`")
            }
            PackNotMoved { .. } => {
                "its mods may not load; move the pack yourself when a build for this version is published"
                    .to_string()
            }
            PackExportWarned { .. } => {
                "the archive was written; check what it left out before sharing it".to_string()
            }
            ContentInstallWarned { plugin, .. } => {
                format!("the install went ahead; turn off '{plugin}' if you do not want its warnings")
            }
            PackSettingDropped { setting, .. } => {
                format!("the instance runs on the default; set `{setting}` yourself if you want it")
            }
            PackIconDropped { .. } => {
                "the instance imported without it; pick an icon in the instance's settings"
                    .to_string()
            }
            PluginImportDeprecated { .. } => {
                "rebuild the plugin against a newer SDK before a later Hestia removes it"
                    .to_string()
            }
            DocumentQuarantined { path, .. } => format!(
                "nothing was deleted — the file is at `{path}`; update hestia if it came from a \
                 newer version, or delete it once you have what you need from it"
            ),
        }
    }
}

impl fmt::Display for WarningInfo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        use WarningInfo::*;
        match self {
            PropertiesSchemaMissing { name } => write!(
                f,
                "'{name}' has no property schema: its server.properties keys cannot be validated"
            ),
            SyncUnitUnsupported {
                instance,
                unit,
                requires,
            } => write!(
                f,
                "'{instance}' cannot share {unit}: that needs Minecraft {requires} or newer"
            ),
            SyncUnitSkipped { unit, detail } => {
                write!(f, "{unit} could not be synced: {detail}")
            }
            ModpackOverridesKept { count, .. } => write!(
                f,
                "{count} file(s) you had edited were kept instead of the modpack's"
            ),
            ModpackFilesExcluded { count, .. } => write!(
                f,
                "{count} client-only mod(s) the pack called server-compatible were not installed"
            ),
            ImportContentMissing { count, .. } => write!(
                f,
                "{count} file(s) were not in the archive and had no download, so they were left out"
            ),
            ContentNotUpdated { count, .. } => write!(
                f,
                "{count} item(s) could not be updated before the launch and kept their version"
            ),
            ServerListInUse { instance, sessions } => write!(
                f,
                "'{instance}' has {sessions} session(s) open: the running game will overwrite this \
                 change to the multiplayer list when it exits"
            ),
            LaunchedOffline { account } => {
                write!(
                    f,
                    "playing offline as '{account}' — this session is not signed in"
                )
            }
            SessionNotVerified { account } => write!(
                f,
                "could not reach Microsoft to refresh '{account}', so this session runs on the \
                 stored sign-in"
            ),
            ServerNotRestarted { server, detail } => {
                write!(f, "'{server}' was stopped for the update and could not be started again: {detail}")
            }
            PackNotMoved {
                pack,
                version_number,
                pack_game_version,
                target,
            } => write!(
                f,
                "the modpack '{pack}' {version_number} is built for Minecraft {pack_game_version} \
                 and has no version for {target}"
            ),
            PackExportWarned { pack, detail } => {
                write!(f, "the {pack} export is not exact: {detail}")
            }
            ContentInstallWarned { plugin, detail } => {
                write!(
                    f,
                    "the plugin '{plugin}' warned about the install: {detail}"
                )
            }
            PackSettingDropped {
                pack,
                setting,
                detail,
            } => write!(f, "the {pack} pack's {setting} was not used: {detail}"),
            PackIconDropped { pack, detail } => {
                write!(f, "the {pack} pack's icon was not used: {detail}")
            }
            PluginImportDeprecated {
                interface,
                deprecated_in,
            } => write!(
                f,
                "the plugin imports {interface}, deprecated since API {deprecated_in}"
            ),
            DocumentQuarantined {
                document, detail, ..
            } => write!(
                f,
                "{document} could not be read and was set aside: {detail}"
            ),
        }
    }
}
