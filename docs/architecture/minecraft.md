# Minecraft providers

*[← Architecture](../architecture.md)*

The engine's `game/` module answers three questions: which distributions can you run, which versions of each, and what
does launching one require. Provisioning a server and launching an instance consume its answers. What is true of the
game whoever asks is [the `minecraft` crate](#the-minecraft-crate).

`game/` holds no state of its own beyond regenerable files under `meta/`: the catalogue readers keep the last good
response in `meta/catalogue/` (the offline fallback).

## The `minecraft` crate

`crates/minecraft` depends on `proto` and `common` only. It reads no launcher state and fetches nothing from upstream:
what depends on the machine or the user (JVM flags, installed memory) is passed in.

| Module              | Role                                                                                                        |
|---------------------|-------------------------------------------------------------------------------------------------------------|
| `launch`            | pure assembly of a `LaunchPlan`: classpath joining and `${placeholder}` substitution                        |
| `launch::jvm`       | the grammar of memory amounts and extra JVM arguments, and whether a heap fits                              |
| `launch::plan`      | what a launch still has to download                                                                         |
| `launch::quickplay` | reads the Quick Play log a 1.20+ client writes, which names the world, server or Realm last joined          |
| `protocol::rcon`    | a minimal RCON client; the Java server console's transport                                                  |
| `protocol::ping`    | Server List Ping to a managed server or a multiplayer-list host                                             |
| `data::world`       | describes a save from its `level.dat`, one reader per edition                                               |
| `data::nbt`         | a small little-endian NBT reader for Bedrock, because `fastnbt` is Java big-endian only                     |
| `data::servers`     | reads and edits `servers.dat` (uncompressed NBT the game rewrites on exit), keeping tags it does not know   |
| `data::properties`  | reads and rewrites `server.properties`                                                                      |
| `meta`              | reads Mojang's piston-meta and the Bedrock server catalogues                                                |
| `rules`             | evaluates Mojang `rules` (below)                                                                            |
| `version`           | reads a version id as its release triple                                                                    |
| `loaders`           | how each pack format names a flavor's loader                                                                |
| `log4j`             | the per-session Log4j2 config each instance launch runs under, Log4Shell-safe (`%m{nolookups}`)             |
| `artifact`          | joins an upstream path under a root without escaping it, and says whether the file is there                 |

`JavaSettings`, the per-entry JVM values, is the engine's (`config/jvm.rs`); `launch` takes the flags it yields. The
engine's `servers/console/` keeps one RCON connection per server and completes commands from the server's own `help`. A
Bedrock server has no RCON; its console is the supervisor's stdin endpoint.

## Editions and flavors

An **edition** (`java` or `bedrock`) comes first; a **flavor** is a distribution within it. One registry looks up by
`(side, edition, id)`, so Bedrock's `vanilla` is not Java's. A flavor declares which sides it serves. Instances are Java
only.

| Edition | Flavor    | Server | Client | Notes                                                    |
|---------|-----------|:------:|:------:|----------------------------------------------------------|
| java    | `vanilla` | yes    | yes    | Mojang's own, built in                                   |
| bedrock | `vanilla` | yes    |        | Bedrock Dedicated Server, built in; native, no Java      |

The registry is runtime-mutable: `register(owner, provider)` adds a provider whose id reads `<owner>.<id>`,
`unregister(owner)` drops an owner's providers, and the built-ins are permanent. A bare name resolves through the
roster (`roster.rs`, shared with the content, Java and pack registries): the built-in of that name first, then the
only provider of that id; an unknown or ambiguous name is a typed error listing the full ids. No other flavor ships
built in; a WASM plugin that exports `flavor-provider` adds its own (`hosted/`).
Tests register the native stand-in `fixture::Flavor` (`crates/engine/tests/fixture/`) through the same call.

**Flavors from plugins.** `flavor-provider` belongs to `hestia:game`, the platform package ([the kernel](plugins.md)):
the host provides it, no built-in owns it and it is never disabled, so a flavor plugin that serves both servers and
instances depends on neither `servers` nor `instances`. The same package lets a plugin read the catalogue, the Java
runtimes, the signed-in accounts (names and ids, never a token) and the processes of the entries in its scope, and add
a Java distribution (`java-provider`). The registry asks a plugin for its offers when it starts and hands them to the
engine through the `Providers` trait; `hosted::flavor::Hosted` wraps each as a `FlavorProvider`, and a flavor that
does not run on this platform is not registered. The plugin only answers: every artifact a profile names is
downloaded by the host under the hosts the plugin was granted, and every path a profile makes the engine run or read
must stay inside the entry (for a client profile, inside the shared libraries folder under `meta/`). The offers are
withdrawn when the plugin is disabled, replaced, removed or trapped out; [what happens to a
provider](../plugins/game.md#what-happens-to-a-provider) says which calls then still work, which answer
`plugin_disabled` and which `provider_unknown`. [The author page](../plugins/game.md) lists the interfaces and
permissions.

A provider names itself in one `FlavorInfo`:

| Field                | Meaning                                                                                           |
|----------------------|---------------------------------------------------------------------------------------------------|
| `id`, `name`, `summary` | what a picker renders                                                                          |
| `sides`              | server, client or both                                                                            |
| `loads`              | the content kind its loader consumes (mods, plugins, none)                                        |
| `loader`, `compatible` | the name a content platform uses for it; absent means the flavor id                             |
| `interchange`        | how each pack format (by id) names this flavor's loader                                           |
| `requires`           | prerequisites on this machine (such as `git`), resolved as missing when the catalogue is built    |

From `loads` plus what the side reads for itself, the entry's accepted content set is composed, so content flows never
change when a flavor is added. A front-end keeps no flavor table.

`entry.flavors` answers one `EditionCatalogue { edition, rules, flavors, nameKey }` per edition the side offers, so a
picker is built from the answer alone. What differs between editions is in the engine's `edition/` module (see
[engine](engine.md#editions)), not in the providers.

`minecraft::rules` evaluates Mojang `rules` (the last applicable rule decides; a rule naming `features` is skipped;
`os.name` and `os.arch` are matched to the host; `os.version` is not evaluated). Libraries and arguments are filtered at
resolve time, so a persisted profile is for the machine that resolved it.

A provider may also override `download_policy(url)` (the policy a profile's artifact is fetched under, `None` for one
the launcher names) and `install`, the hook that builds what a profile cannot name.

## Profiles

`resolve()` turns *(flavor, version, optional loader version)* into a `ServerProfile` or `InstanceProfile`. Profiles
are engine types stored on the entry records; no channel hands one to a client.

- A **server profile** has a `ServerRuntime`: `Java { jar, launch, java_major, jvm_args }` (`jar` is `Download` or
  `Built { filename }`; `launch` is `Jar` or `ArgsFile`) or `Native { archive, executable, env }` for BDS. The variant
  is the type, so Java settings cannot be applied to a native server.
- An **instance profile** carries the client jar, libraries, asset index and arguments.
- A flavor may recommend JVM flags. They are the last fallback, beneath the entry's `jvm-args` and
  `defaults.jvm-args`, and `server info` names which layer supplied the flags.

```mermaid
flowchart LR
    REQ["flavor + version<br/>+ loader version?"] --> RES["resolve()"]
    META["game/catalogue/<br/>mojang, bedrock"] --> RES
    RES --> PROF["Server / InstanceProfile"]
    PROF --> INST["install<br/>(only if built)"] --> MAT
    PROF --> MAT["materialize"] --> PLAN["LaunchPlan<br/>program, args, cwd"]
```

`game/catalogue/` fetches the upstream catalogues and `minecraft::meta` reads Mojang's piston-meta in its own JSON
shape. **Mojang's manifest is the ordering ground truth**:
whether one version is newer than another (so whether an update is a downgrade) is its position in the catalogue, never
a parsed version string. It also supplies release or snapshot status.

## The launch pipeline

**`materialize`** (`game/materialize.rs`) idempotently ensures profile pieces on disk:

| Piece         | Where it lands                                                                       |
|---------------|--------------------------------------------------------------------------------------|
| single jars   | the entry's `data/`, or `meta/versions/`                                             |
| libraries     | Maven layout under `meta/libraries/`                                                 |
| assets        | `meta/assets/indexes/<id>.json` and `meta/assets/objects/<hh>/<hash>`                |
| natives       | unpacked into `meta/natives/<version>/`                                              |

Downloads are verified wherever upstream publishes a hash, with bounded concurrency. Because the roots are shared, a
second instance on the same version costs almost nothing.

Pre-1.19 clients need two extras. Their natives ship as one classifier jar per OS, which `materialize` unpacks into the
natives directory (later versions ship rule-gated libraries, so the list is empty). An asset index flagged `virtual` or
`map_to_resources` belongs to a client that reads assets by path, so the hashed store is mirrored to a named tree under
`meta/assets/virtual/<id>/` or the instance's `resources/`, and `${game_assets}` points at it.

## Bedrock Dedicated Server

`game/bedrock/` is the one Bedrock provider.

- Installing unpacks Mojang's zip over `data/`, keeping files the user owns, and copies the zip's own `server.properties`
  aside as the properties schema.
- The version list merges Mojang's download links with the Bedrock-OSS feed (previews are snapshots); downloads are
  pinned to `www.minecraft.net`.
- BDS 1.26 serves only NetherNet, so Hestia writes `transport=nethernet` before every start. There is no RakNet ping;
  status comes from the console.
- Worlds are LevelDB with a little-endian `level.dat`, read by `minecraft::data::nbt`; `game/bedrock/import.rs` brings
  a `.mcworld` in.
