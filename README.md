<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/hero/hero-dark.png">
    <img src="assets/hero/hero-light.png" alt="Hestia" width="440">
  </picture>
</p>

<p align="center">
  <b>Play Minecraft and host servers, from one place.</b><br>
  A launcher for your instances, a host for your servers, and a CLI for the computers without a screen.
</p>

<p align="center">
  <a href="https://github.com/prytaneum/hestia/releases"><img alt="Download" src="https://img.shields.io/badge/download-releases-e8873d?style=flat-square"></a>
  <a href="https://github.com/prytaneum/hestia/actions/workflows/ci.yml"><img alt="CI" src="https://img.shields.io/github/actions/workflow/status/prytaneum/hestia/ci.yml?style=flat-square&label=ci"></a>
  <img alt="Platforms" src="https://img.shields.io/badge/linux%20%C2%B7%20windows-x86__64-lightgrey?style=flat-square">
  <a href="LICENSE"><img alt="License" src="https://img.shields.io/badge/license-GPL--3.0-blue?style=flat-square"></a>
</p>

<p align="center">
  <img src="assets/screenshots/instances.png" alt="The instances page, with six instances on different loaders and versions" width="820">
</p>

## Play

Each instance has its own version, loader, mods, worlds and settings. Hestia downloads the game and the Java it needs.

- **Import** from Prism Launcher, MultiMC, the Modrinth App, CurseForge or the Minecraft Launcher, or from a game
  folder, `.mrpack` or `.zip`.
- **Export** to Hestia, `.mrpack` or Prism, and choose which files to include.
- **Sync** game options, the server list, command history, creative hotbars and resource packs between instances.
- **Jump back in** to recent worlds, servers and instances from the library.
- **Skins and capes** are saved in one place, previewed in 3D and equipped from there.
- **Screenshots** from every instance are on one page.
- **Discord** can show what you play, as Minecraft or as Hestia.

### Mods, plugins and packs

Search Modrinth, CurseForge and Hangar without leaving the app. Hestia only offers versions that fit your instance or
server.

<p align="center">
  <img src="assets/screenshots/content.png" alt="Searching for mods to add to an instance" width="820">
</p>

See which version each item can update to, then update one or all of them. When a file is on more than one source, you
choose where its updates come from.

<p align="center">
  <img src="assets/screenshots/mods.png" alt="The mods installed in an instance" width="820">
</p>

## Host

Create a server, accept the EULA and start it. It keeps running after you close the app. Hosting needs
[Hestia Server](#install) on the computer that runs the servers.

<p align="center">
  <img src="assets/screenshots/server.png" alt="A running server with its CPU and memory use, console and details" width="820">
</p>

- **Console** with command completion, past logs and crash reports.
- **Backups** while the server runs. Restore one in place, or create a new server from it.
- **Schedules** for backups, restarts, stops, starts and commands. Players are warned before a restart or stop.
- **Players**: operators, whitelist, bans and kicks.
- **Files and worlds**: browse, edit, upload and download files, and switch between worlds.
- **Modpacks**: create a server from one, or install and update one on an existing server.
- **Import** a server you already have from a folder or `.zip`.
- **Crashes**: a server can restart itself after one.

## From the terminal

`hestia` manages the same servers as the app.

```bash
hestia server create survival --software paper --game-version 26.3
hestia server start survival
hestia server console survival
```

<p align="center">
  <img src="assets/demo/server.gif" alt="Creating a Paper server, starting it and running a command on it" width="820">
</p>

Recent Minecraft versions turn the whitelist on for new servers. Add players with
`hestia server player allow survival <player>`, or open the server to everyone with `hestia server whitelist off survival`.

**Add plugins and mods.**

<p align="center">
  <img src="assets/demo/content.gif" alt="Searching for plugins and adding two of them to a server" width="820">
</p>

**Back up now, and every night from now on.**

<p align="center">
  <img src="assets/demo/backup.gif" alt="Backing up a running server, then scheduling backups and restarts" width="820">
</p>

Every command has `--help`, and `--json` for scripts.

## Servers on other computers

Hestia can manage servers on a home server or a VPS next to the ones on your own computer. Run `hestia pair` on the
computer that hosts, then enter the code in the app or with `hestia context add`.

<p align="center">
  <img src="assets/demo/remote.gif" alt="Pairing a laptop with a home server and managing its servers" width="820">
</p>

If the host does not accept remote connections yet, `hestia pair` shows what to change. The default port is 7420.

## What it supports

| Area                | Supported                                                                                   |
|:--------------------|:--------------------------------------------------------------------------------------------|
| **Instances**       | Vanilla, Fabric, Quilt, Forge, NeoForge                                                     |
| **Servers**         | Vanilla, Paper, Folia, Purpur, Spigot, CraftBukkit, Fabric, Quilt, Forge, NeoForge          |
| **Content sources** | Modrinth, CurseForge, Hangar (Paper, Folia and Purpur servers), local files                 |
| **Java**            | Mojang, Adoptium, Azul Zulu, or one already installed                                       |
| **Languages**       | English, Brazilian Portuguese                                                               |

Spigot and CraftBukkit are built on the computer that hosts them, so the first build takes several minutes. On Linux it
needs `git`.

Bedrock Edition is not supported. Instances are managed in the app only, not in the CLI.

## Install

Download from the [releases page](https://github.com/prytaneum/hestia/releases). Hestia comes in separate packages, so
install what you need:

| Package           | For                                                         | Linux (x86_64)              | Windows (x86_64)   |
|:------------------|:------------------------------------------------------------|:----------------------------|:-------------------|
| **Hestia**        | Playing, and managing servers from a window                 | `.deb`, `.rpm`, `.AppImage` | `.exe` installer   |
| **Hestia Server** | Hosting servers on this computer. Includes the CLI          | `.deb`, `.rpm`              | `.exe` installer   |
| **Hestia CLI**    | Managing servers on other computers from a terminal         | `.deb`, `.rpm`              | In Hestia Server's installer, without the daemon |

To host, start the daemon:

```bash
hestia daemon start            # for your user
hestia daemon autostart on     # and at every login
```

On a Linux computer that only hosts, you can run it as a system service instead:

```bash
sudo systemctl enable --now hestiad
sudo usermod -aG hestia "$USER"    # lets you use it, after you log in again
```

Your data is in `~/.local/share/Hestia` on Linux and `%APPDATA%\Hestia` on Windows. The system service keeps its own in
`/var/lib/hestia`. Set `HESTIA_HOME` to use another folder.

## Build from source

You need [mise](https://mise.jdx.dev), which installs Rust, Bun and the Tauri CLI. On Linux, also install WebKitGTK
(`libwebkit2gtk-4.1-dev` and `librsvg2-dev` on Debian and Ubuntu).

```bash
git clone https://github.com/prytaneum/hestia && cd hestia
mise install
(cd apps/web && bun install)
mise run desktop
```

| Command            | What it does                                            |
|:-------------------|:--------------------------------------------------------|
| `mise run desktop` | Run the app with the web dev server                     |
| `mise run dev`     | Run the daemon and the app, restarting the daemon on changes |
| `mise run check`   | Check formatting, lints and types                       |
| `mise run bundle`  | Build the installers and packages for your system       |

## License

[GPL-3.0-only](LICENSE) © toraaoo, published by [prytaneum](https://github.com/prytaneum).

The player models and instance icon symbols come from [Modrinth](https://github.com/modrinth/code) (GPL-3.0-only,
© Rinth, Inc. and contributors).

Not an official Minecraft product. Not approved by or associated with Mojang or Microsoft.
