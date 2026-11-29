# Servers

Host Minecraft servers your friends can join, Java or Bedrock.

A server is fully provisioned when you create it: the server jar, a Java runtime, the EULA and a port of its own. Once
it runs it does not depend on the launcher: close the window and it keeps serving.

## What it manages

- Creating, starting, stopping and removing servers
- The console, over RCON or the server's own input
- Backups, on demand or on a schedule
- Version changes in place, with a backup taken first
- `server.properties` and the server's memory and Java settings

## Turning it off

Turning Servers off stops Hestia from managing servers. Nothing is deleted: your servers, their worlds, backups and
settings stay on disk, and a server that is running keeps running. Turn it back on and they are all there.

Plugins that work with servers need this plugin enabled.
