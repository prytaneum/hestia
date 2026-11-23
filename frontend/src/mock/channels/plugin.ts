import type {
  GrantedPermission,
  InstalledGrant,
  PluginInfo,
  RepositoryInfo,
} from '@/api/types';

import { bool, type ChannelHandlers, fail, ok, str, strings } from '../support';

const permission = (
  name: string,
  prompt: string,
  rest: Partial<GrantedPermission> = {},
): GrantedPermission => ({
  permission: name,
  tier: 'sandboxed',
  prompt,
  optional: false,
  entries: false,
  ...rest,
});

const restartGuardPermissions: GrantedPermission[] = [
  permission('servers:files-read', 'Read files in your servers', {
    scope: {
      kind: 'paths',
      values: ['mods', 'config/app.toml'],
      unhashed: [],
      programs: [],
    },
    entries: true,
  }),
  permission('network:connect', 'Reach other computers on the internet', {
    scope: {
      kind: 'hosts',
      values: ['status.example.org'],
      unhashed: ['status.example.org'],
      programs: [],
    },
  }),
  permission('servers:console', 'Send commands to your servers', {
    optional: true,
    entries: true,
  }),
  permission('servers:restore', 'Restore backups over your servers', {
    tier: 'unrestricted',
    optional: true,
    entries: true,
  }),
  permission('process:spawn', 'Run programs on this computer', {
    tier: 'unrestricted',
    scope: {
      kind: 'programs',
      values: [],
      unhashed: [],
      programs: [
        {
          path: '/usr/bin/gamemoderun',
          args: [],
          sha256:
            '9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08',
          wrapper: true,
        },
      ],
    },
  }),
];

const builtin = (id: string, name: string): PluginInfo => ({
  id,
  name,
  kind: 'builtin',
  source: 'builtin',
  version: '1.0.0-beta.3',
  state: 'enabled',
  provides: `hestia:${id}`,
  requires: [],
  commands: [],
  optional: [],
});

let plugins: PluginInfo[] = [
  builtin('servers', 'Servers'),
  builtin('instances', 'Instances'),
  builtin('content', 'Content'),
  {
    id: 'restart-guard',
    name: 'Restart Guard',
    kind: 'wasm',
    source: 'repository',
    version: '0.3.1',
    state: 'enabled',
    requires: ['servers'],
    commands: [],
    optional: ['servers:console'],
    entries: { all: false, ids: ['smp'] },
  },
  {
    id: 'backup-plus',
    name: 'Backup Plus',
    kind: 'wasm',
    source: 'repository',
    version: '1.2.0',
    state: 'enabled',
    requires: ['restart-guard'],
    commands: [],
    optional: [],
  },
];

const find = (id: string): PluginInfo =>
  plugins.find((candidate) => candidate.id === id) ??
  fail('not_found', `no plugin '${id}'`, {
    kind: 'plugin_not_found',
    plugin: id,
  });

const amend = (id: string, change: Partial<PluginInfo>): PluginInfo => {
  const next = { ...find(id), ...change };
  plugins = plugins.map((plugin) => (plugin.id === id ? next : plugin));
  return next;
};

const set = (id: string, state: PluginInfo['state']): PluginInfo =>
  amend(id, { state });

const dependentsOf = (id: string): string[] =>
  plugins
    .filter(
      (plugin) => plugin.state === 'enabled' && plugin.requires.includes(id),
    )
    .flatMap((plugin) => [plugin.id, ...dependentsOf(plugin.id)]);

const required = (id: string, dependents: string[]): never =>
  fail(
    'bad_request',
    `plugin '${id}' is required by ${dependents.join(', ')}`,
    {
      kind: 'plugin_required',
      plugin: id,
      dependents,
    },
  );

const enable = (id: string): PluginInfo => {
  for (const requirement of find(id).requires) {
    if (find(requirement).state !== 'enabled') enable(requirement);
  }
  return set(id, 'enabled');
};

const grants: Record<string, GrantedPermission[]> = {
  'restart-guard': restartGuardPermissions,
};

const FINGERPRINT =
  'a1b2c3d4e5f60718293a4b5c6d7e8f90a1b2c3d4e5f60718293a4b5c6d7e8f90';

let repositories: RepositoryInfo[] = [
  {
    id: 'community',
    url: 'https://plugins.hestia.example/index.json',
    signer: FINGERPRINT,
  },
];

const repositoryMissing = (id: string): never =>
  fail('not_found', `no repository '${id}'`, {
    kind: 'plugin_repository_not_found',
    repository: id,
  });

export const channels: ChannelHandlers = {
  'plugin.list': () => plugins,
  'plugin.repo.list': () => repositories,
  'plugin.repo.add': (p) => {
    const id = str(p, 'id');
    if (repositories.some((repository) => repository.id === id)) {
      fail('bad_request', `repository '${id}' is already added`, {
        kind: 'plugin_repository_exists',
        repository: id,
      });
    }
    const key = str(p, 'key').trim().split('\n').at(-1)?.trim() ?? '';
    if (!key.startsWith('RW')) {
      const detail = 'the repository key is not a minisign public key';
      fail('bad_request', `plugin not trusted: ${detail}`, {
        kind: 'plugin_untrusted',
        detail,
      });
    }
    const added = { id, url: str(p, 'url'), signer: FINGERPRINT };
    repositories = [...repositories, added];
    return added;
  },
  'plugin.repo.remove': (p) => {
    const id = str(p, 'id');
    if (!repositories.some((repository) => repository.id === id)) {
      repositoryMissing(id);
    }
    repositories = repositories.filter((repository) => repository.id !== id);
    return ok();
  },
  'plugin.grant': (p): InstalledGrant => {
    const plugin = find(str(p, 'id'));
    if (plugin.kind === 'builtin') {
      fail('bad_request', `plugin '${plugin.id}' is built in`, {
        kind: 'plugin_builtin',
        plugin: plugin.id,
      });
    }
    const permissions = grants[plugin.id] ?? [];
    return {
      grant: {
        permissions,
        contributes: [],
        requires: plugin.requires
          .filter((id) => find(id).kind === 'builtin')
          .map((id) => `hestia:${id}`),
        dependencies: [],
        schedules: [],
      },
      granted: permissions
        .filter(
          (held) => !held.optional || plugin.optional.includes(held.permission),
        )
        .map((held) => held.permission),
      signer: {
        repository: 'community',
        fingerprint:
          'a1b2c3d4e5f60718293a4b5c6d7e8f90a1b2c3d4e5f60718293a4b5c6d7e8f90',
        official: false,
      },
    };
  },
  'plugin.permission': (p) => {
    const plugin = find(str(p, 'id'));
    const name = str(p, 'permission');
    const rest = plugin.optional.filter((held) => held !== name);
    return amend(plugin.id, {
      optional: bool(p, 'granted') ? [...rest, name] : rest,
    });
  },
  'plugin.entries': (p) => {
    const entries = p.entries;
    return amend(str(p, 'id'), {
      entries: entries?.all
        ? { all: true, ids: [] }
        : { all: false, ids: strings(entries ?? {}, 'ids') },
    });
  },
  'plugin.enable': (p) => enable(str(p, 'id')),
  'plugin.disable': (p) => {
    const id = str(p, 'id');
    const dependents = dependentsOf(id);
    if (dependents.length > 0 && !bool(p, 'cascade')) required(id, dependents);
    for (const dependent of dependents) set(dependent, 'disabled');
    return set(id, 'disabled');
  },
  'plugin.remove': (p) => {
    const id = str(p, 'id');
    if (find(id).kind === 'builtin') {
      fail('bad_request', `plugin '${id}' is built in and cannot be removed`, {
        kind: 'plugin_builtin',
        plugin: id,
      });
    }
    const dependents = plugins
      .filter((plugin) => plugin.requires.includes(id))
      .map((plugin) => plugin.id);
    if (dependents.length > 0) required(id, dependents);
    plugins = plugins.filter((plugin) => plugin.id !== id);
    return ok();
  },
};
