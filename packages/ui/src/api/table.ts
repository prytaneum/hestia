import type { Table } from '../wire/codec';

export const table: Table = {
  "types": {
    "hestia:content/content-install.pack-installed": {
      "record": [
        {
          "name": "entry",
          "type": "string"
        },
        {
          "name": "entry-name",
          "type": "string"
        }
      ]
    },
    "hestia:content/content-install.pack-ref": {
      "record": [
        {
          "name": "source",
          "type": "string"
        },
        {
          "name": "project",
          "type": "string"
        },
        {
          "name": "version",
          "type": "string"
        },
        {
          "name": "url",
          "type": "string"
        }
      ]
    },
    "hestia:content/content-install.pack-target": {
      "variant": [
        {
          "name": "create",
          "type": "string"
        },
        {
          "name": "existing",
          "type": "string"
        }
      ]
    },
    "hestia:content/types.add-item": {
      "record": [
        {
          "name": "project",
          "type": "string"
        },
        {
          "name": "version",
          "type": "string"
        },
        {
          "name": "url",
          "type": "string"
        },
        {
          "name": "source",
          "type": "string"
        }
      ]
    },
    "hestia:content/types.artifact": {
      "record": [
        {
          "name": "url",
          "type": "string"
        },
        {
          "name": "filename",
          "type": "string"
        },
        {
          "name": "size",
          "type": "u64"
        },
        {
          "name": "checksum",
          "type": {
            "option": {
              "named": "hestia:content/types.checksum"
            }
          }
        },
        {
          "name": "unhashed",
          "type": "bool"
        }
      ]
    },
    "hestia:content/types.checksum": {
      "record": [
        {
          "name": "algorithm",
          "type": {
            "named": "hestia:content/types.hash-algorithm"
          }
        },
        {
          "name": "hex",
          "type": "string"
        }
      ]
    },
    "hestia:content/types.content-dependency": {
      "record": [
        {
          "name": "project-id",
          "type": "string"
        },
        {
          "name": "version-id",
          "type": "string"
        },
        {
          "name": "kind",
          "type": {
            "named": "hestia:content/types.dependency-kind"
          }
        }
      ]
    },
    "hestia:content/types.content-file": {
      "record": [
        {
          "name": "artifact",
          "type": {
            "named": "hestia:content/types.artifact"
          }
        },
        {
          "name": "primary",
          "type": "bool"
        }
      ]
    },
    "hestia:content/types.content-kind": {
      "enum": [
        "mod",
        "modpack",
        "resource-pack",
        "shader",
        "data-pack",
        "plugin",
        "behavior-pack"
      ]
    },
    "hestia:content/types.content-project": {
      "record": [
        {
          "name": "source",
          "type": "string"
        },
        {
          "name": "id",
          "type": "string"
        },
        {
          "name": "slug",
          "type": "string"
        },
        {
          "name": "kind",
          "type": {
            "named": "hestia:content/types.content-kind"
          }
        },
        {
          "name": "kinds",
          "type": {
            "list": {
              "named": "hestia:content/types.content-kind"
            }
          }
        },
        {
          "name": "title",
          "type": "string"
        },
        {
          "name": "description",
          "type": "string"
        },
        {
          "name": "body",
          "type": "string"
        },
        {
          "name": "author",
          "type": "string"
        },
        {
          "name": "categories",
          "type": {
            "list": "string"
          }
        },
        {
          "name": "downloads",
          "type": "u64"
        },
        {
          "name": "follows",
          "type": "u64"
        },
        {
          "name": "icon-url",
          "type": "string"
        },
        {
          "name": "gallery",
          "type": {
            "list": {
              "named": "hestia:content/types.gallery-image"
            }
          }
        },
        {
          "name": "client-side",
          "type": {
            "named": "hestia:content/types.side-support"
          }
        },
        {
          "name": "server-side",
          "type": {
            "named": "hestia:content/types.side-support"
          }
        }
      ]
    },
    "hestia:content/types.content-update": {
      "record": [
        {
          "name": "kind",
          "type": {
            "named": "hestia:content/types.content-kind"
          }
        },
        {
          "name": "title",
          "type": "string"
        },
        {
          "name": "held",
          "type": "bool"
        },
        {
          "name": "filename",
          "type": "string"
        },
        {
          "name": "project-id",
          "type": "string"
        },
        {
          "name": "current-version-id",
          "type": "string"
        },
        {
          "name": "current-version-number",
          "type": "string"
        },
        {
          "name": "latest-version-id",
          "type": "string"
        },
        {
          "name": "latest-version-number",
          "type": "string"
        },
        {
          "name": "updatable",
          "type": "bool"
        }
      ]
    },
    "hestia:content/types.content-version": {
      "record": [
        {
          "name": "source",
          "type": "string"
        },
        {
          "name": "id",
          "type": "string"
        },
        {
          "name": "project-id",
          "type": "string"
        },
        {
          "name": "name",
          "type": "string"
        },
        {
          "name": "version-number",
          "type": "string"
        },
        {
          "name": "channel",
          "type": {
            "named": "hestia:content/types.release-channel"
          }
        },
        {
          "name": "game-versions",
          "type": {
            "list": "string"
          }
        },
        {
          "name": "loaders",
          "type": {
            "list": "string"
          }
        },
        {
          "name": "featured",
          "type": "bool"
        },
        {
          "name": "date-published",
          "type": "string"
        },
        {
          "name": "downloads",
          "type": "u64"
        },
        {
          "name": "files",
          "type": {
            "list": {
              "named": "hestia:content/types.content-file"
            }
          }
        },
        {
          "name": "dependencies",
          "type": {
            "list": {
              "named": "hestia:content/types.content-dependency"
            }
          }
        }
      ]
    },
    "hestia:content/types.dependency-kind": {
      "enum": [
        "required",
        "optional",
        "incompatible",
        "embedded"
      ]
    },
    "hestia:content/types.edition": {
      "enum": [
        "java",
        "bedrock"
      ]
    },
    "hestia:content/types.entry": {
      "record": [
        {
          "name": "kind",
          "type": {
            "named": "hestia:content/types.entry-kind"
          }
        },
        {
          "name": "id",
          "type": "string"
        }
      ]
    },
    "hestia:content/types.entry-kind": {
      "enum": [
        "server",
        "instance"
      ]
    },
    "hestia:content/types.gallery-image": {
      "record": [
        {
          "name": "url",
          "type": "string"
        },
        {
          "name": "featured",
          "type": "bool"
        },
        {
          "name": "title",
          "type": "string"
        },
        {
          "name": "description",
          "type": "string"
        }
      ]
    },
    "hestia:content/types.hash-algorithm": {
      "enum": [
        "sha1",
        "sha256",
        "sha512"
      ]
    },
    "hestia:content/types.installed": {
      "record": [
        {
          "name": "items",
          "type": {
            "list": {
              "named": "hestia:content/types.installed-content"
            }
          }
        },
        {
          "name": "failures",
          "type": {
            "list": "string"
          }
        }
      ]
    },
    "hestia:content/types.installed-content": {
      "record": [
        {
          "name": "kind",
          "type": {
            "named": "hestia:content/types.content-kind"
          }
        },
        {
          "name": "source",
          "type": "string"
        },
        {
          "name": "project-id",
          "type": "string"
        },
        {
          "name": "slug",
          "type": "string"
        },
        {
          "name": "title",
          "type": "string"
        },
        {
          "name": "version-id",
          "type": "string"
        },
        {
          "name": "version-number",
          "type": "string"
        },
        {
          "name": "filename",
          "type": "string"
        },
        {
          "name": "sha1",
          "type": "string"
        },
        {
          "name": "url",
          "type": "string"
        },
        {
          "name": "origin",
          "type": "string"
        },
        {
          "name": "enabled",
          "type": "bool"
        },
        {
          "name": "held",
          "type": "bool"
        },
        {
          "name": "worlds",
          "type": {
            "list": "string"
          }
        }
      ]
    },
    "hestia:content/types.release-channel": {
      "enum": [
        "release",
        "beta",
        "alpha"
      ]
    },
    "hestia:content/types.search-query": {
      "record": [
        {
          "name": "source",
          "type": "string"
        },
        {
          "name": "kind",
          "type": {
            "named": "hestia:content/types.content-kind"
          }
        },
        {
          "name": "query",
          "type": "string"
        },
        {
          "name": "loaders",
          "type": {
            "list": "string"
          }
        },
        {
          "name": "game-version",
          "type": {
            "option": "string"
          }
        },
        {
          "name": "categories",
          "type": {
            "list": "string"
          }
        },
        {
          "name": "sort",
          "type": {
            "named": "hestia:content/types.search-sort"
          }
        },
        {
          "name": "limit",
          "type": "u32"
        },
        {
          "name": "offset",
          "type": "u32"
        }
      ]
    },
    "hestia:content/types.search-result": {
      "record": [
        {
          "name": "hits",
          "type": {
            "list": {
              "named": "hestia:content/types.content-project"
            }
          }
        },
        {
          "name": "offset",
          "type": "u32"
        },
        {
          "name": "limit",
          "type": "u32"
        },
        {
          "name": "total",
          "type": "u32"
        }
      ]
    },
    "hestia:content/types.search-sort": {
      "enum": [
        "relevance",
        "downloads",
        "follows",
        "newest",
        "updated"
      ]
    },
    "hestia:content/types.side-support": {
      "enum": [
        "required",
        "optional",
        "unsupported",
        "unknown"
      ]
    },
    "hestia:content/types.source-decl": {
      "record": [
        {
          "name": "id",
          "type": "string"
        },
        {
          "name": "name",
          "type": "string"
        },
        {
          "name": "kinds",
          "type": {
            "list": {
              "named": "hestia:content/types.content-kind"
            }
          }
        },
        {
          "name": "editions",
          "type": {
            "list": {
              "named": "hestia:content/types.edition"
            }
          }
        }
      ]
    },
    "hestia:content/types.version-query": {
      "record": [
        {
          "name": "source",
          "type": "string"
        },
        {
          "name": "project",
          "type": "string"
        },
        {
          "name": "loaders",
          "type": {
            "list": "string"
          }
        },
        {
          "name": "game-version",
          "type": {
            "option": "string"
          }
        }
      ]
    },
    "hestia:game/types.account": {
      "record": [
        {
          "name": "uuid",
          "type": "string"
        },
        {
          "name": "name",
          "type": "string"
        },
        {
          "name": "needs-reauth",
          "type": "bool"
        }
      ]
    },
    "hestia:game/types.content-kind": {
      "enum": [
        "mod",
        "modpack",
        "resource-pack",
        "shader",
        "data-pack",
        "plugin",
        "behavior-pack"
      ]
    },
    "hestia:game/types.edition": {
      "enum": [
        "java",
        "bedrock"
      ]
    },
    "hestia:game/types.flavor": {
      "record": [
        {
          "name": "id",
          "type": "string"
        },
        {
          "name": "name",
          "type": "string"
        },
        {
          "name": "summary",
          "type": "string"
        },
        {
          "name": "accepts",
          "type": {
            "list": {
              "named": "hestia:game/types.content-kind"
            }
          }
        }
      ]
    },
    "hestia:game/types.game-version": {
      "record": [
        {
          "name": "id",
          "type": "string"
        },
        {
          "name": "kind",
          "type": {
            "named": "hestia:game/types.version-kind"
          }
        },
        {
          "name": "stable",
          "type": "bool"
        }
      ]
    },
    "hestia:game/types.java-release": {
      "record": [
        {
          "name": "major",
          "type": "s32"
        },
        {
          "name": "lts",
          "type": "bool"
        }
      ]
    },
    "hestia:game/types.java-runtime": {
      "record": [
        {
          "name": "vendor",
          "type": "string"
        },
        {
          "name": "major",
          "type": "s32"
        },
        {
          "name": "release-name",
          "type": "string"
        },
        {
          "name": "in-use",
          "type": "bool"
        }
      ]
    },
    "hestia:game/types.process": {
      "record": [
        {
          "name": "id",
          "type": "string"
        },
        {
          "name": "entry",
          "type": "string"
        },
        {
          "name": "running",
          "type": "bool"
        }
      ]
    },
    "hestia:game/types.side": {
      "enum": [
        "server",
        "client"
      ]
    },
    "hestia:game/types.version-kind": {
      "enum": [
        "release",
        "snapshot",
        "old-beta",
        "old-alpha"
      ]
    },
    "hestia:instances/on-instance-changed.changed": {
      "record": [
        {
          "name": "instance",
          "type": "string"
        }
      ]
    },
    "hestia:instances/on-instance-exited.exited": {
      "record": [
        {
          "name": "instance",
          "type": "string"
        },
        {
          "name": "session",
          "type": "string"
        },
        {
          "name": "played-seconds",
          "type": "s64"
        }
      ]
    },
    "hestia:instances/on-instance-launched.launched": {
      "record": [
        {
          "name": "instance",
          "type": "string"
        },
        {
          "name": "session",
          "type": "string"
        }
      ]
    },
    "hestia:instances/types.instance": {
      "record": [
        {
          "name": "id",
          "type": "string"
        },
        {
          "name": "name",
          "type": "string"
        },
        {
          "name": "flavor",
          "type": "string"
        },
        {
          "name": "game-version",
          "type": "string"
        },
        {
          "name": "loader-version",
          "type": {
            "option": "string"
          }
        },
        {
          "name": "java-major",
          "type": "s32"
        },
        {
          "name": "last-played-unix",
          "type": {
            "option": "s64"
          }
        },
        {
          "name": "playtime-seconds",
          "type": "s64"
        }
      ]
    },
    "hestia:instances/types.screenshot": {
      "record": [
        {
          "name": "file",
          "type": "string"
        },
        {
          "name": "taken-unix",
          "type": "s64"
        },
        {
          "name": "bytes",
          "type": "u64"
        }
      ]
    },
    "hestia:instances/types.server-entry": {
      "record": [
        {
          "name": "name",
          "type": "string"
        },
        {
          "name": "address",
          "type": "string"
        },
        {
          "name": "accept-textures",
          "type": "bool"
        }
      ]
    },
    "hestia:instances/types.session": {
      "record": [
        {
          "name": "process-id",
          "type": "string"
        },
        {
          "name": "pid",
          "type": "u32"
        }
      ]
    },
    "hestia:instances/types.world-info": {
      "record": [
        {
          "name": "folder",
          "type": "string"
        },
        {
          "name": "name",
          "type": "string"
        },
        {
          "name": "version",
          "type": "string"
        },
        {
          "name": "last-played-unix",
          "type": {
            "option": "s64"
          }
        },
        {
          "name": "size-bytes",
          "type": "u64"
        }
      ]
    },
    "hestia:kernel/app.app-info": {
      "record": [
        {
          "name": "name",
          "type": "string"
        },
        {
          "name": "version",
          "type": "string"
        },
        {
          "name": "channel",
          "type": "string"
        },
        {
          "name": "os",
          "type": "string"
        },
        {
          "name": "arch",
          "type": "string"
        },
        {
          "name": "online",
          "type": "bool"
        }
      ]
    },
    "hestia:kernel/notify.badge": {
      "variant": [
        {
          "name": "dot"
        },
        {
          "name": "count",
          "type": "u32"
        }
      ]
    },
    "hestia:kernel/notify.level": {
      "enum": [
        "info",
        "warn",
        "error"
      ]
    },
    "hestia:kernel/permissions.entry-scope": {
      "record": [
        {
          "name": "all",
          "type": "bool"
        },
        {
          "name": "ids",
          "type": {
            "list": "string"
          }
        }
      ]
    },
    "hestia:servers/on-server-changed.changed": {
      "record": [
        {
          "name": "server",
          "type": "string"
        }
      ]
    },
    "hestia:servers/on-server-ready.ready": {
      "record": [
        {
          "name": "server",
          "type": "string"
        }
      ]
    },
    "hestia:servers/on-server-started.started": {
      "record": [
        {
          "name": "server",
          "type": "string"
        }
      ]
    },
    "hestia:servers/on-server-stopped.stopped": {
      "record": [
        {
          "name": "server",
          "type": "string"
        },
        {
          "name": "success",
          "type": "bool"
        },
        {
          "name": "exit-code",
          "type": {
            "option": "s32"
          }
        }
      ]
    },
    "hestia:servers/types.backup": {
      "record": [
        {
          "name": "id",
          "type": "string"
        },
        {
          "name": "kind",
          "type": {
            "named": "hestia:servers/types.backup-kind"
          }
        },
        {
          "name": "created-unix",
          "type": "s64"
        },
        {
          "name": "size",
          "type": "u64"
        }
      ]
    },
    "hestia:servers/types.backup-kind": {
      "enum": [
        "manual",
        "scheduled",
        "update"
      ]
    },
    "hestia:servers/types.edition": {
      "enum": [
        "java",
        "bedrock"
      ]
    },
    "hestia:servers/types.file-entry": {
      "record": [
        {
          "name": "name",
          "type": "string"
        },
        {
          "name": "path",
          "type": "string"
        },
        {
          "name": "dir",
          "type": "bool"
        },
        {
          "name": "size",
          "type": "u64"
        }
      ]
    },
    "hestia:servers/types.new-server": {
      "record": [
        {
          "name": "name",
          "type": "string"
        },
        {
          "name": "edition",
          "type": {
            "named": "hestia:servers/types.edition"
          }
        },
        {
          "name": "flavor",
          "type": "string"
        },
        {
          "name": "version",
          "type": "string"
        },
        {
          "name": "loader-version",
          "type": {
            "option": "string"
          }
        },
        {
          "name": "port",
          "type": {
            "option": "u16"
          }
        },
        {
          "name": "eula",
          "type": "bool"
        }
      ]
    },
    "hestia:servers/types.ping-reply": {
      "record": [
        {
          "name": "players-online",
          "type": "u32"
        },
        {
          "name": "players-max",
          "type": "u32"
        },
        {
          "name": "motd",
          "type": "string"
        },
        {
          "name": "version",
          "type": "string"
        }
      ]
    },
    "hestia:servers/types.server": {
      "record": [
        {
          "name": "id",
          "type": "string"
        },
        {
          "name": "name",
          "type": "string"
        },
        {
          "name": "flavor",
          "type": "string"
        },
        {
          "name": "game-version",
          "type": "string"
        },
        {
          "name": "loader-version",
          "type": {
            "option": "string"
          }
        },
        {
          "name": "edition",
          "type": {
            "named": "hestia:servers/types.edition"
          }
        },
        {
          "name": "ready",
          "type": "bool"
        },
        {
          "name": "game-port",
          "type": "u16"
        },
        {
          "name": "running",
          "type": "bool"
        }
      ]
    },
    "hestia:servers/types.server-details": {
      "record": [
        {
          "name": "id",
          "type": "string"
        },
        {
          "name": "name",
          "type": "string"
        },
        {
          "name": "flavor",
          "type": "string"
        },
        {
          "name": "game-version",
          "type": "string"
        },
        {
          "name": "loader-version",
          "type": {
            "option": "string"
          }
        },
        {
          "name": "java-major",
          "type": {
            "option": "s32"
          }
        },
        {
          "name": "game-port",
          "type": "u16"
        },
        {
          "name": "disk-bytes",
          "type": "u64"
        }
      ]
    },
    "hestia:servers/types.task": {
      "record": [
        {
          "name": "id",
          "type": "string"
        },
        {
          "name": "action",
          "type": {
            "named": "hestia:servers/types.task-action"
          }
        },
        {
          "name": "command",
          "type": "string"
        },
        {
          "name": "schedule",
          "type": "string"
        },
        {
          "name": "enabled",
          "type": "bool"
        },
        {
          "name": "retention",
          "type": {
            "option": "u32"
          }
        },
        {
          "name": "last-run-unix",
          "type": "s64"
        }
      ]
    },
    "hestia:servers/types.task-action": {
      "enum": [
        "restart",
        "command",
        "backup"
      ]
    },
    "hestia:servers/types.world-info": {
      "record": [
        {
          "name": "folder",
          "type": "string"
        },
        {
          "name": "name",
          "type": "string"
        },
        {
          "name": "version",
          "type": "string"
        },
        {
          "name": "hardcore",
          "type": "bool"
        },
        {
          "name": "size-bytes",
          "type": "u64"
        }
      ]
    }
  },
  "functions": [
    {
      "interface": "hestia:kernel/app",
      "name": "info",
      "params": [],
      "result": {
        "named": "hestia:kernel/app.app-info"
      },
      "long": false,
      "timeout": 10
    },
    {
      "interface": "hestia:kernel/messages",
      "name": "text",
      "params": [
        {
          "name": "key",
          "type": "string"
        },
        {
          "name": "args",
          "type": {
            "list": {
              "tuple": [
                "string",
                "string"
              ]
            }
          }
        }
      ],
      "result": "string",
      "long": false,
      "timeout": 10
    },
    {
      "interface": "hestia:kernel/permissions",
      "name": "granted",
      "params": [
        {
          "name": "permission",
          "type": "string"
        }
      ],
      "result": "bool",
      "long": false,
      "timeout": 10
    },
    {
      "interface": "hestia:kernel/permissions",
      "name": "entries",
      "params": [],
      "result": {
        "named": "hestia:kernel/permissions.entry-scope"
      },
      "long": false,
      "timeout": 10
    },
    {
      "interface": "hestia:kernel/notify",
      "name": "notify",
      "params": [
        {
          "name": "level",
          "type": {
            "named": "hestia:kernel/notify.level"
          }
        },
        {
          "name": "message",
          "type": "string"
        }
      ],
      "long": false,
      "timeout": 10
    },
    {
      "interface": "hestia:kernel/notify",
      "name": "confirm",
      "params": [
        {
          "name": "message",
          "type": "string"
        }
      ],
      "result": "bool",
      "long": false,
      "timeout": 10
    },
    {
      "interface": "hestia:kernel/notify",
      "name": "open-url",
      "params": [
        {
          "name": "url",
          "type": "string"
        }
      ],
      "long": false,
      "timeout": 10
    },
    {
      "interface": "hestia:kernel/notify",
      "name": "set-badge",
      "params": [
        {
          "name": "page",
          "type": "string"
        },
        {
          "name": "badge",
          "type": {
            "option": {
              "named": "hestia:kernel/notify.badge"
            }
          }
        }
      ],
      "long": false,
      "timeout": 10
    },
    {
      "interface": "hestia:kernel/settings",
      "name": "get",
      "params": [
        {
          "name": "key",
          "type": "string"
        }
      ],
      "result": {
        "option": "string"
      },
      "long": false,
      "timeout": 10
    },
    {
      "interface": "hestia:kernel/settings",
      "name": "set",
      "params": [
        {
          "name": "key",
          "type": "string"
        },
        {
          "name": "value",
          "type": "string"
        }
      ],
      "long": false,
      "timeout": 10
    },
    {
      "interface": "hestia:game/flavors",
      "name": "offered",
      "params": [
        {
          "name": "side",
          "type": {
            "named": "hestia:game/types.side"
          }
        },
        {
          "name": "edition",
          "type": {
            "named": "hestia:game/types.edition"
          }
        }
      ],
      "result": {
        "list": {
          "named": "hestia:game/types.flavor"
        }
      },
      "long": false,
      "timeout": 10
    },
    {
      "interface": "hestia:game/flavors",
      "name": "versions",
      "params": [
        {
          "name": "side",
          "type": {
            "named": "hestia:game/types.side"
          }
        },
        {
          "name": "edition",
          "type": {
            "named": "hestia:game/types.edition"
          }
        },
        {
          "name": "flavor",
          "type": "string"
        }
      ],
      "result": {
        "list": {
          "named": "hestia:game/types.game-version"
        }
      },
      "long": false,
      "timeout": 10
    },
    {
      "interface": "hestia:game/flavors",
      "name": "loaders",
      "params": [
        {
          "name": "side",
          "type": {
            "named": "hestia:game/types.side"
          }
        },
        {
          "name": "edition",
          "type": {
            "named": "hestia:game/types.edition"
          }
        },
        {
          "name": "flavor",
          "type": "string"
        },
        {
          "name": "version",
          "type": "string"
        }
      ],
      "result": {
        "list": "string"
      },
      "long": false,
      "timeout": 10
    },
    {
      "interface": "hestia:game/java-read",
      "name": "installed",
      "params": [],
      "result": {
        "list": {
          "named": "hestia:game/types.java-runtime"
        }
      },
      "long": false,
      "timeout": 10
    },
    {
      "interface": "hestia:game/java-read",
      "name": "releases",
      "params": [],
      "result": {
        "list": {
          "named": "hestia:game/types.java-release"
        }
      },
      "long": false,
      "timeout": 10
    },
    {
      "interface": "hestia:game/java-install",
      "name": "install",
      "params": [
        {
          "name": "major",
          "type": "s32"
        },
        {
          "name": "force",
          "type": "bool"
        },
        {
          "name": "provider",
          "type": {
            "option": "string"
          }
        }
      ],
      "result": {
        "named": "hestia:game/types.java-runtime"
      },
      "long": true,
      "timeout": 3600
    },
    {
      "interface": "hestia:game/java-uninstall",
      "name": "uninstall",
      "params": [
        {
          "name": "major",
          "type": "s32"
        }
      ],
      "long": false,
      "timeout": 10
    },
    {
      "interface": "hestia:game/accounts",
      "name": "signed-in",
      "params": [],
      "result": {
        "list": {
          "named": "hestia:game/types.account"
        }
      },
      "long": false,
      "timeout": 10
    },
    {
      "interface": "hestia:game/processes",
      "name": "tracked",
      "params": [],
      "result": {
        "list": {
          "named": "hestia:game/types.process"
        }
      },
      "long": false,
      "timeout": 10
    },
    {
      "interface": "hestia:instances/instance-read",
      "name": "list",
      "params": [],
      "result": {
        "list": {
          "named": "hestia:instances/types.instance"
        }
      },
      "long": false,
      "timeout": 10
    },
    {
      "interface": "hestia:instances/instance-read",
      "name": "info",
      "params": [
        {
          "name": "instance",
          "type": "string"
        }
      ],
      "result": {
        "named": "hestia:instances/types.instance"
      },
      "long": false,
      "timeout": 10
    },
    {
      "interface": "hestia:instances/instance-read",
      "name": "worlds",
      "params": [
        {
          "name": "instance",
          "type": "string"
        }
      ],
      "result": {
        "list": {
          "named": "hestia:instances/types.world-info"
        }
      },
      "long": false,
      "timeout": 10
    },
    {
      "interface": "hestia:instances/instance-read",
      "name": "servers",
      "params": [
        {
          "name": "instance",
          "type": "string"
        }
      ],
      "result": {
        "list": {
          "named": "hestia:instances/types.server-entry"
        }
      },
      "long": false,
      "timeout": 10
    },
    {
      "interface": "hestia:instances/instance-read",
      "name": "screenshots",
      "params": [
        {
          "name": "instance",
          "type": "string"
        }
      ],
      "result": {
        "list": {
          "named": "hestia:instances/types.screenshot"
        }
      },
      "long": false,
      "timeout": 10
    },
    {
      "interface": "hestia:instances/instance-manage",
      "name": "create",
      "params": [
        {
          "name": "name",
          "type": "string"
        },
        {
          "name": "flavor",
          "type": "string"
        },
        {
          "name": "version",
          "type": "string"
        },
        {
          "name": "loader-version",
          "type": {
            "option": "string"
          }
        }
      ],
      "result": {
        "named": "hestia:instances/types.instance"
      },
      "long": false,
      "timeout": 60
    },
    {
      "interface": "hestia:instances/instance-manage",
      "name": "rename",
      "params": [
        {
          "name": "instance",
          "type": "string"
        },
        {
          "name": "name",
          "type": "string"
        }
      ],
      "result": "string",
      "long": false,
      "timeout": 10
    },
    {
      "interface": "hestia:instances/instance-manage",
      "name": "remove",
      "params": [
        {
          "name": "instance",
          "type": "string"
        }
      ],
      "long": false,
      "timeout": 10
    },
    {
      "interface": "hestia:instances/instance-manage",
      "name": "config-get",
      "params": [
        {
          "name": "instance",
          "type": "string"
        },
        {
          "name": "key",
          "type": "string"
        }
      ],
      "result": "string",
      "long": false,
      "timeout": 10
    },
    {
      "interface": "hestia:instances/instance-manage",
      "name": "config-set",
      "params": [
        {
          "name": "instance",
          "type": "string"
        },
        {
          "name": "key",
          "type": "string"
        },
        {
          "name": "value",
          "type": "string"
        }
      ],
      "long": false,
      "timeout": 10
    },
    {
      "interface": "hestia:instances/instance-manage",
      "name": "update",
      "params": [
        {
          "name": "instance",
          "type": "string"
        },
        {
          "name": "version",
          "type": "string"
        },
        {
          "name": "loader-version",
          "type": {
            "option": "string"
          }
        },
        {
          "name": "allow-downgrade",
          "type": "bool"
        }
      ],
      "result": {
        "named": "hestia:instances/types.instance"
      },
      "long": true,
      "timeout": 3600
    },
    {
      "interface": "hestia:instances/instance-launch",
      "name": "launch",
      "params": [
        {
          "name": "instance",
          "type": "string"
        },
        {
          "name": "account",
          "type": {
            "option": "string"
          }
        },
        {
          "name": "new-session",
          "type": "bool"
        }
      ],
      "result": {
        "named": "hestia:instances/types.session"
      },
      "long": true,
      "timeout": 3600
    },
    {
      "interface": "hestia:instances/instance-launch",
      "name": "stop",
      "params": [
        {
          "name": "instance",
          "type": "string"
        },
        {
          "name": "session",
          "type": {
            "option": "string"
          }
        }
      ],
      "long": false,
      "timeout": 10
    },
    {
      "interface": "hestia:servers/server-read",
      "name": "list",
      "params": [],
      "result": {
        "list": {
          "named": "hestia:servers/types.server"
        }
      },
      "long": false,
      "timeout": 10
    },
    {
      "interface": "hestia:servers/server-read",
      "name": "details",
      "params": [
        {
          "name": "server",
          "type": "string"
        }
      ],
      "result": {
        "named": "hestia:servers/types.server-details"
      },
      "long": false,
      "timeout": 10
    },
    {
      "interface": "hestia:servers/server-read",
      "name": "status",
      "params": [
        {
          "name": "server",
          "type": "string"
        }
      ],
      "result": {
        "named": "hestia:servers/types.server"
      },
      "long": false,
      "timeout": 10
    },
    {
      "interface": "hestia:servers/server-read",
      "name": "ping",
      "params": [
        {
          "name": "server",
          "type": "string"
        }
      ],
      "result": {
        "named": "hestia:servers/types.ping-reply"
      },
      "long": false,
      "timeout": 10
    },
    {
      "interface": "hestia:servers/server-read",
      "name": "worlds",
      "params": [
        {
          "name": "server",
          "type": "string"
        }
      ],
      "result": {
        "list": {
          "named": "hestia:servers/types.world-info"
        }
      },
      "long": false,
      "timeout": 10
    },
    {
      "interface": "hestia:servers/server-read",
      "name": "backups",
      "params": [
        {
          "name": "server",
          "type": "string"
        }
      ],
      "result": {
        "list": {
          "named": "hestia:servers/types.backup"
        }
      },
      "long": false,
      "timeout": 10
    },
    {
      "interface": "hestia:servers/server-read",
      "name": "tasks",
      "params": [
        {
          "name": "server",
          "type": "string"
        }
      ],
      "result": {
        "list": {
          "named": "hestia:servers/types.task"
        }
      },
      "long": false,
      "timeout": 10
    },
    {
      "interface": "hestia:servers/server-manage",
      "name": "create",
      "params": [
        {
          "name": "spec",
          "type": {
            "named": "hestia:servers/types.new-server"
          }
        }
      ],
      "result": {
        "named": "hestia:servers/types.server"
      },
      "long": true,
      "timeout": 3600
    },
    {
      "interface": "hestia:servers/server-manage",
      "name": "change-version",
      "params": [
        {
          "name": "server",
          "type": "string"
        },
        {
          "name": "version",
          "type": "string"
        },
        {
          "name": "loader-version",
          "type": {
            "option": "string"
          }
        },
        {
          "name": "allow-downgrade",
          "type": "bool"
        },
        {
          "name": "restart",
          "type": "bool"
        }
      ],
      "result": {
        "named": "hestia:servers/types.server"
      },
      "long": true,
      "timeout": 3600
    },
    {
      "interface": "hestia:servers/server-manage",
      "name": "rename",
      "params": [
        {
          "name": "server",
          "type": "string"
        },
        {
          "name": "name",
          "type": "string"
        }
      ],
      "long": false,
      "timeout": 10
    },
    {
      "interface": "hestia:servers/server-manage",
      "name": "remove",
      "params": [
        {
          "name": "server",
          "type": "string"
        }
      ],
      "long": false,
      "timeout": 10
    },
    {
      "interface": "hestia:servers/server-manage",
      "name": "set-config",
      "params": [
        {
          "name": "server",
          "type": "string"
        },
        {
          "name": "key",
          "type": "string"
        },
        {
          "name": "value",
          "type": "string"
        }
      ],
      "long": false,
      "timeout": 10
    },
    {
      "interface": "hestia:servers/server-control",
      "name": "start",
      "params": [
        {
          "name": "server",
          "type": "string"
        }
      ],
      "long": false,
      "timeout": 60
    },
    {
      "interface": "hestia:servers/server-control",
      "name": "stop",
      "params": [
        {
          "name": "server",
          "type": "string"
        }
      ],
      "long": false,
      "timeout": 10
    },
    {
      "interface": "hestia:servers/server-control",
      "name": "restart",
      "params": [
        {
          "name": "server",
          "type": "string"
        }
      ],
      "long": false,
      "timeout": 150
    },
    {
      "interface": "hestia:servers/server-console",
      "name": "command",
      "params": [
        {
          "name": "server",
          "type": "string"
        },
        {
          "name": "command",
          "type": "string"
        }
      ],
      "result": "string",
      "long": false,
      "timeout": 10
    },
    {
      "interface": "hestia:servers/server-files-read",
      "name": "list",
      "params": [
        {
          "name": "server",
          "type": "string"
        },
        {
          "name": "path",
          "type": "string"
        }
      ],
      "result": {
        "list": {
          "named": "hestia:servers/types.file-entry"
        }
      },
      "long": false,
      "timeout": 10
    },
    {
      "interface": "hestia:servers/server-files-read",
      "name": "read",
      "params": [
        {
          "name": "server",
          "type": "string"
        },
        {
          "name": "path",
          "type": "string"
        }
      ],
      "result": "string",
      "long": false,
      "timeout": 10
    },
    {
      "interface": "hestia:servers/server-files",
      "name": "write",
      "params": [
        {
          "name": "server",
          "type": "string"
        },
        {
          "name": "path",
          "type": "string"
        },
        {
          "name": "content",
          "type": "string"
        }
      ],
      "long": false,
      "timeout": 10
    },
    {
      "interface": "hestia:servers/server-files",
      "name": "make-directory",
      "params": [
        {
          "name": "server",
          "type": "string"
        },
        {
          "name": "path",
          "type": "string"
        }
      ],
      "long": false,
      "timeout": 10
    },
    {
      "interface": "hestia:servers/server-files",
      "name": "move",
      "params": [
        {
          "name": "server",
          "type": "string"
        },
        {
          "name": "source",
          "type": "string"
        },
        {
          "name": "destination",
          "type": "string"
        }
      ],
      "long": false,
      "timeout": 600
    },
    {
      "interface": "hestia:servers/server-files",
      "name": "copy",
      "params": [
        {
          "name": "server",
          "type": "string"
        },
        {
          "name": "source",
          "type": "string"
        },
        {
          "name": "destination",
          "type": "string"
        }
      ],
      "long": false,
      "timeout": 600
    },
    {
      "interface": "hestia:servers/server-files",
      "name": "remove",
      "params": [
        {
          "name": "server",
          "type": "string"
        },
        {
          "name": "paths",
          "type": {
            "list": "string"
          }
        }
      ],
      "long": false,
      "timeout": 600
    },
    {
      "interface": "hestia:servers/server-files",
      "name": "extract",
      "params": [
        {
          "name": "server",
          "type": "string"
        },
        {
          "name": "source",
          "type": "string"
        },
        {
          "name": "destination",
          "type": "string"
        }
      ],
      "long": false,
      "timeout": 600
    },
    {
      "interface": "hestia:servers/server-backup",
      "name": "create",
      "params": [
        {
          "name": "server",
          "type": "string"
        }
      ],
      "result": {
        "named": "hestia:servers/types.backup"
      },
      "long": true,
      "timeout": 3600
    },
    {
      "interface": "hestia:servers/server-restore",
      "name": "restore",
      "params": [
        {
          "name": "server",
          "type": "string"
        },
        {
          "name": "backup",
          "type": "string"
        }
      ],
      "result": {
        "named": "hestia:servers/types.backup"
      },
      "long": true,
      "timeout": 3600
    },
    {
      "interface": "hestia:servers/server-restore",
      "name": "remove",
      "params": [
        {
          "name": "server",
          "type": "string"
        },
        {
          "name": "backup",
          "type": "string"
        }
      ],
      "long": false,
      "timeout": 10
    },
    {
      "interface": "hestia:servers/server-tasks",
      "name": "save",
      "params": [
        {
          "name": "server",
          "type": "string"
        },
        {
          "name": "task",
          "type": {
            "named": "hestia:servers/types.task"
          }
        }
      ],
      "result": {
        "named": "hestia:servers/types.task"
      },
      "long": false,
      "timeout": 10
    },
    {
      "interface": "hestia:servers/server-tasks",
      "name": "remove",
      "params": [
        {
          "name": "server",
          "type": "string"
        },
        {
          "name": "id",
          "type": "string"
        }
      ],
      "long": false,
      "timeout": 10
    },
    {
      "interface": "hestia:content/content-read",
      "name": "sources",
      "params": [],
      "result": {
        "list": {
          "named": "hestia:content/types.source-decl"
        }
      },
      "long": false,
      "timeout": 10
    },
    {
      "interface": "hestia:content/content-read",
      "name": "search",
      "params": [
        {
          "name": "query",
          "type": {
            "named": "hestia:content/types.search-query"
          }
        }
      ],
      "result": {
        "named": "hestia:content/types.search-result"
      },
      "long": false,
      "timeout": 10
    },
    {
      "interface": "hestia:content/content-read",
      "name": "project",
      "params": [
        {
          "name": "source",
          "type": "string"
        },
        {
          "name": "project",
          "type": "string"
        },
        {
          "name": "kind",
          "type": {
            "option": {
              "named": "hestia:content/types.content-kind"
            }
          }
        }
      ],
      "result": {
        "named": "hestia:content/types.content-project"
      },
      "long": false,
      "timeout": 10
    },
    {
      "interface": "hestia:content/content-read",
      "name": "versions",
      "params": [
        {
          "name": "query",
          "type": {
            "named": "hestia:content/types.version-query"
          }
        }
      ],
      "result": {
        "list": {
          "named": "hestia:content/types.content-version"
        }
      },
      "long": false,
      "timeout": 10
    },
    {
      "interface": "hestia:content/content-read",
      "name": "installed",
      "params": [
        {
          "name": "entry",
          "type": {
            "named": "hestia:content/types.entry"
          }
        },
        {
          "name": "kind",
          "type": {
            "named": "hestia:content/types.content-kind"
          }
        }
      ],
      "result": {
        "list": {
          "named": "hestia:content/types.installed-content"
        }
      },
      "long": false,
      "timeout": 20
    },
    {
      "interface": "hestia:content/content-read",
      "name": "check-updates",
      "params": [
        {
          "name": "entry",
          "type": {
            "named": "hestia:content/types.entry"
          }
        },
        {
          "name": "kind",
          "type": {
            "named": "hestia:content/types.content-kind"
          }
        },
        {
          "name": "refresh",
          "type": "bool"
        }
      ],
      "result": {
        "list": {
          "named": "hestia:content/types.content-update"
        }
      },
      "long": false,
      "timeout": 240
    },
    {
      "interface": "hestia:content/content-install",
      "name": "add",
      "params": [
        {
          "name": "entry",
          "type": {
            "named": "hestia:content/types.entry"
          }
        },
        {
          "name": "kind",
          "type": {
            "named": "hestia:content/types.content-kind"
          }
        },
        {
          "name": "source",
          "type": "string"
        },
        {
          "name": "items",
          "type": {
            "list": {
              "named": "hestia:content/types.add-item"
            }
          }
        }
      ],
      "result": {
        "named": "hestia:content/types.installed"
      },
      "long": true,
      "timeout": 3600
    },
    {
      "interface": "hestia:content/content-install",
      "name": "remove",
      "params": [
        {
          "name": "entry",
          "type": {
            "named": "hestia:content/types.entry"
          }
        },
        {
          "name": "kind",
          "type": {
            "named": "hestia:content/types.content-kind"
          }
        },
        {
          "name": "items",
          "type": {
            "list": "string"
          }
        }
      ],
      "long": false,
      "timeout": 20
    },
    {
      "interface": "hestia:content/content-install",
      "name": "enable",
      "params": [
        {
          "name": "entry",
          "type": {
            "named": "hestia:content/types.entry"
          }
        },
        {
          "name": "kind",
          "type": {
            "named": "hestia:content/types.content-kind"
          }
        },
        {
          "name": "item",
          "type": "string"
        },
        {
          "name": "enabled",
          "type": "bool"
        }
      ],
      "long": false,
      "timeout": 20
    },
    {
      "interface": "hestia:content/content-install",
      "name": "hold",
      "params": [
        {
          "name": "entry",
          "type": {
            "named": "hestia:content/types.entry"
          }
        },
        {
          "name": "kind",
          "type": {
            "named": "hestia:content/types.content-kind"
          }
        },
        {
          "name": "item",
          "type": "string"
        },
        {
          "name": "held",
          "type": "bool"
        }
      ],
      "long": false,
      "timeout": 20
    },
    {
      "interface": "hestia:content/content-install",
      "name": "set-version",
      "params": [
        {
          "name": "entry",
          "type": {
            "named": "hestia:content/types.entry"
          }
        },
        {
          "name": "kind",
          "type": {
            "named": "hestia:content/types.content-kind"
          }
        },
        {
          "name": "item",
          "type": "string"
        },
        {
          "name": "version",
          "type": "string"
        }
      ],
      "result": {
        "named": "hestia:content/types.installed"
      },
      "long": true,
      "timeout": 3600
    },
    {
      "interface": "hestia:content/content-install",
      "name": "update",
      "params": [
        {
          "name": "entry",
          "type": {
            "named": "hestia:content/types.entry"
          }
        },
        {
          "name": "kind",
          "type": {
            "named": "hestia:content/types.content-kind"
          }
        },
        {
          "name": "items",
          "type": {
            "list": "string"
          }
        }
      ],
      "result": {
        "named": "hestia:content/types.installed"
      },
      "long": true,
      "timeout": 3600
    },
    {
      "interface": "hestia:content/content-install",
      "name": "install-pack",
      "params": [
        {
          "name": "side",
          "type": {
            "named": "hestia:content/types.entry-kind"
          }
        },
        {
          "name": "pack",
          "type": {
            "named": "hestia:content/content-install.pack-ref"
          }
        },
        {
          "name": "target",
          "type": {
            "named": "hestia:content/content-install.pack-target"
          }
        },
        {
          "name": "eula",
          "type": "bool"
        }
      ],
      "result": {
        "named": "hestia:content/content-install.pack-installed"
      },
      "long": true,
      "timeout": 3600
    },
    {
      "interface": "hestia:content/content-install",
      "name": "update-pack",
      "params": [
        {
          "name": "entry",
          "type": {
            "named": "hestia:content/types.entry"
          }
        },
        {
          "name": "version",
          "type": "string"
        },
        {
          "name": "allow-downgrade",
          "type": "bool"
        }
      ],
      "result": {
        "named": "hestia:content/content-install.pack-installed"
      },
      "long": true,
      "timeout": 3600
    }
  ],
  "topics": [
    {
      "interface": "hestia:instances/on-instance-launched",
      "event": {
        "named": "hestia:instances/on-instance-launched.launched"
      }
    },
    {
      "interface": "hestia:instances/on-instance-exited",
      "event": {
        "named": "hestia:instances/on-instance-exited.exited"
      }
    },
    {
      "interface": "hestia:instances/on-instance-changed",
      "event": {
        "named": "hestia:instances/on-instance-changed.changed"
      }
    },
    {
      "interface": "hestia:servers/on-server-started",
      "event": {
        "named": "hestia:servers/on-server-started.started"
      }
    },
    {
      "interface": "hestia:servers/on-server-ready",
      "event": {
        "named": "hestia:servers/on-server-ready.ready"
      }
    },
    {
      "interface": "hestia:servers/on-server-stopped",
      "event": {
        "named": "hestia:servers/on-server-stopped.stopped"
      }
    },
    {
      "interface": "hestia:servers/on-server-changed",
      "event": {
        "named": "hestia:servers/on-server-changed.changed"
      }
    },
    {
      "interface": "hestia:content/on-content-changed",
      "event": {
        "named": "hestia:content/types.entry"
      }
    }
  ],
  "versions": {
    "hestia:content": "0.1.0",
    "hestia:game": "0.1.0",
    "hestia:instances": "0.1.0",
    "hestia:kernel": "0.1.0",
    "hestia:servers": "0.1.0"
  }
};
