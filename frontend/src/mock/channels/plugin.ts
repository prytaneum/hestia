import type {
  Catalogue,
  CatalogueEntry,
  Choice,
  EntryScope,
  GrantedPermission,
  Inspection,
  InstalledGrant,
  PluginIcon,
  PluginInfo,
  PluginUpdatesResult,
  RepositoryInfo,
  SignerInfo,
  UpdateInspection,
} from '@/api/types';
import { jobIdOf, runPlan } from '../job';
import * as settings from '../state/settings';
import { bool, type ChannelHandlers, fail, ok, str, strings } from '../support';

const PIXEL =
  'iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==';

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
  permission('secrets', 'Keep secrets for itself'),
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
  hasIcon: false,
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
    commands: [
      {
        name: 'sweep',
        summary: 'Restart the servers that crashed',
        args: [
          {
            name: 'server',
            kind: 'string',
            required: true,
            summary: 'The server to check',
          },
          {
            name: 'attempts',
            kind: 'integer',
            required: false,
            summary: 'How many restarts to try',
          },
          { name: 'dry', kind: 'boolean', required: false, summary: '' },
        ],
      },
    ],
    optional: ['servers:console'],
    entries: { all: false, ids: ['smp'] },
    hasIcon: true,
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
    hasIcon: false,
  },
];

const find = (id: string): PluginInfo =>
  plugins.find((candidate) => candidate.id === id) ??
  fail('not_found', `no plugin '${id}'`, {
    kind: 'plugin_not_found',
    plugin: id,
  });

const guestOf = (id: string): PluginInfo => {
  const plugin = find(id);
  if (plugin.kind === 'builtin') {
    fail('bad_request', `plugin '${id}' is built in`, {
      kind: 'plugin_builtin',
      plugin: id,
    });
  }
  return plugin;
};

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

const seededSigner: SignerInfo = {
  repository: 'community',
  fingerprint: FINGERPRINT,
  official: false,
};

const signers: Record<string, SignerInfo | undefined> = {
  'restart-guard': seededSigner,
  'backup-plus': seededSigner,
};

let repositories: RepositoryInfo[] = [
  {
    id: 'community',
    url: 'https://plugins.hestia.example/index.json',
    signer: FINGERPRINT,
  },
];

const LISTING_AUTHOR =
  'c0ffee00112233445566778899aabbccddeeff00112233445566778899aabbcc';

const listings: Omit<CatalogueEntry, 'repository'>[] = [
  {
    id: 'tidy-logs',
    name: 'Tidy Logs',
    summary: 'Rotate and compress server logs on a schedule',
    author: LISTING_AUTHOR,
    version: '1.1.0',
    icon: true,
  },
  {
    id: 'log-kit',
    name: 'Log Kit',
    summary: 'Read and search the logs of your servers',
    author: LISTING_AUTHOR,
    version: '0.4.0',
    icon: false,
  },
  {
    id: 'restart-guard',
    name: 'Restart Guard',
    summary: 'Restart the servers that crashed',
    author: FINGERPRINT,
    version: '0.4.0',
    icon: true,
  },
  {
    id: 'backup-plus',
    name: 'Backup Plus',
    summary: 'Back up your servers before every change',
    author: FINGERPRINT,
    version: '1.3.0',
    icon: false,
  },
];

const grantOf = (
  permissions: GrantedPermission[],
  rest: Partial<Inspection['grant']> = {},
): Inspection['grant'] => ({
  permissions,
  contributes: [],
  requires: ['hestia:servers'],
  dependencies: [],
  schedules: [],
  ...rest,
});

const signedBy = {
  repository: 'community',
  fingerprint: LISTING_AUTHOR,
  official: false,
};

const logKit: Inspection = {
  id: 'log-kit',
  name: 'Log Kit',
  version: '0.4.0',
  grant: grantOf([
    permission('servers:files-read', 'Read files in your servers', {
      scope: { kind: 'paths', values: ['logs'], unhashed: [], programs: [] },
      entries: true,
    }),
  ]),
  warnings: [],
  plan: [],
  signer: signedBy,
  approvalDigest: 'digest-log-kit',
};

const tidyLogs: Inspection = {
  id: 'tidy-logs',
  name: 'Tidy Logs',
  version: '1.1.0',
  grant: grantOf(restartGuardPermissions, {
    dependencies: [{ id: 'log-kit', range: '^0.4' }],
    schedules: [{ id: 'rotate', every: '6h' }],
  }),
  warnings: [],
  plan: [logKit],
  signer: signedBy,
  approvalDigest: 'digest-tidy-logs',
};

const releases: Record<string, Inspection> = {
  'tidy-logs': tidyLogs,
  'log-kit': logKit,
};

const directoryPlugin: Inspection = {
  id: 'my-plugin',
  name: 'My Plugin',
  version: '0.1.0',
  grant: grantOf([
    permission('servers:console', 'Send commands to your servers', {
      optional: true,
      entries: true,
    }),
  ]),
  warnings: [
    {
      kind: 'plugin_import_deprecated',
      interface: 'hestia:servers/files',
      deprecated_in: '1.0.0',
    },
  ],
  plan: [],
  approvalDigest: 'digest-my-plugin',
};

const newerRestartGuard: Inspection = {
  id: 'restart-guard',
  name: 'Restart Guard',
  version: '0.4.0',
  grant: grantOf([
    ...restartGuardPermissions.map((held) =>
      held.permission === 'network:connect'
        ? permission('network:connect', held.prompt, {
            scope: {
              kind: 'hosts',
              values: ['status.example.org', 'alerts.example.org'],
              unhashed: [],
              programs: [],
            },
          })
        : held,
    ),
    permission('servers:backup', 'Make backups of your servers', {
      optional: true,
      entries: true,
    }),
  ]),
  warnings: [],
  plan: [],
  signer: seededSigner,
  approvalDigest: 'digest-restart-guard-0.4.0',
};

const newerBackupPlus: Inspection = {
  id: 'backup-plus',
  name: 'Backup Plus',
  version: '1.3.0',
  grant: grantOf([]),
  warnings: [],
  plan: [],
  signer: seededSigner,
  approvalDigest: 'digest-backup-plus-1.3.0',
};

const newer: Record<string, UpdateInspection> = {
  'restart-guard': {
    installed: '0.3.1',
    inspection: newerRestartGuard,
    widened: true,
    added: {
      permissions: [
        permission('network:connect', 'Reach other computers on the internet', {
          scope: {
            kind: 'hosts',
            values: ['alerts.example.org'],
            unhashed: [],
            programs: [],
          },
        }),
      ],
      requires: [],
      dependencies: [],
      contributes: [],
      schedules: [],
      newOptional: [
        permission('servers:backup', 'Make backups of your servers', {
          optional: true,
          entries: true,
        }),
      ],
    },
  },
  'backup-plus': {
    installed: '1.2.0',
    inspection: newerBackupPlus,
    widened: false,
    added: {
      permissions: [],
      requires: [],
      dependencies: [],
      contributes: [],
      schedules: [],
      newOptional: [],
    },
  },
};

let outdated = Object.keys(newer);

const upToDate = (id: string): UpdateInspection => {
  const update = newer[id];
  if (!update || !outdated.includes(id)) {
    fail('bad_request', `plugin '${id}' is up to date`, {
      kind: 'plugin_up_to_date',
      plugin: id,
    });
  }
  return update;
};

const adopt = (
  inspection: Inspection,
  source: PluginInfo['source'],
  choice: Choice,
): PluginInfo => {
  if (plugins.some((plugin) => plugin.id === inspection.id)) {
    fail('bad_request', `plugin '${inspection.id}' is already installed`, {
      kind: 'plugin_exists',
      plugin: inspection.id,
    });
  }
  for (const member of inspection.plan) {
    if (!plugins.some((plugin) => plugin.id === member.id)) {
      adopt(member, source, { optional: [], entries: { all: false, ids: [] } });
    }
  }
  const info: PluginInfo = {
    id: inspection.id,
    name: inspection.name,
    kind: 'wasm',
    source,
    version: inspection.version,
    state: 'enabled',
    requires: [
      ...inspection.grant.requires.map((name) => name.replace('hestia:', '')),
      ...inspection.plan.map((member) => member.id),
    ],
    commands: [],
    hasIcon: false,
    optional: choice.optional,
    entries: inspection.grant.permissions.some((held) => held.entries)
      ? choice.entries
      : undefined,
  };
  grants[info.id] = inspection.grant.permissions;
  signers[info.id] = inspection.signer;
  plugins = [...plugins, info];
  return info;
};

const choiceOf = (
  choice:
    | (Omit<Partial<Choice>, 'entries'> & { entries?: Partial<EntryScope> })
    | undefined,
): Choice => ({
  optional: choice?.optional ?? [],
  entries: {
    all: choice?.entries?.all ?? false,
    ids: choice?.entries?.ids ?? [],
  },
});

const approved = (inspection: Inspection, digest: string): Inspection =>
  inspection.approvalDigest === digest
    ? inspection
    : fail('bad_request', `plugin '${inspection.id}' changed`, {
        kind: 'plugin_changed',
        plugin: inspection.id,
      });

const release = (repository: string, id: string): Inspection => {
  if (!repositories.some((held) => held.id === repository)) {
    repositoryMissing(repository);
  }
  return (
    releases[id] ??
    fail('not_found', `no release of '${id}'`, {
      kind: 'plugin_release_not_found',
      repository,
      plugin: id,
    })
  );
};

const developerOnly = (): void => {
  if (!settings.enabled('plugins.developer')) {
    fail('bad_request', 'developer mode is off', {
      kind: 'plugin_developer_mode',
    });
  }
};

const repositoryMissing = (id: string): never =>
  fail('not_found', `no repository '${id}'`, {
    kind: 'plugin_repository_not_found',
    repository: id,
  });

export const channels: ChannelHandlers = {
  'plugin.list': () => plugins,
  'plugin.repo.list': () => repositories,
  'plugin.repo.browse': (): Catalogue => ({
    entries: repositories.some(({ id }) => id === 'community')
      ? listings.map((listing) => ({ repository: 'community', ...listing }))
      : [],
    revoked: [],
    failed: [],
    stale: [],
  }),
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
  'plugin.updates': (): PluginUpdatesResult => ({
    updates: outdated.map((id) => ({
      id,
      repository: 'community',
      installed: newer[id].installed,
      available: newer[id].inspection.version,
    })),
    revoked: [],
    failed: [],
  }),
  'plugin.update.inspect': (p) => upToDate(str(p, 'id')),
  'plugin.update': (p) => {
    const id = str(p, 'id');
    const { inspection } = upToDate(id);
    approved(inspection, str(p, 'approvalDigest'));
    outdated = outdated.filter((held) => held !== id);
    grants[id] = inspection.grant.permissions;
    return amend(id, { version: inspection.version });
  },
  'plugin.release.inspect': (p) => release(str(p, 'repository'), str(p, 'id')),
  'plugin.release.install': (p) =>
    adopt(
      approved(
        release(str(p.release ?? {}, 'repository'), str(p.release ?? {}, 'id')),
        str(p, 'approvalDigest'),
      ),
      'repository',
      choiceOf(p.choice),
    ),
  'plugin.inspect': () => {
    developerOnly();
    return directoryPlugin;
  },
  'plugin.install': (p) => {
    developerOnly();
    return adopt(
      approved(directoryPlugin, str(p, 'approvalDigest')),
      'dev',
      choiceOf(p.choice),
    );
  },
  'plugin.icon': (p): PluginIcon => {
    const plugin = guestOf(str(p, 'id'));
    return plugin.hasIcon ? { image: { mime: 'image/png', bytes: PIXEL } } : {};
  },
  'plugin.grant': (p): InstalledGrant => {
    const plugin = guestOf(str(p, 'id'));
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
      signer: signers[plugin.id],
    };
  },
  'plugin.secret.set': (p) => {
    const plugin = guestOf(str(p, 'id'));
    if (
      !(grants[plugin.id] ?? []).some((held) => held.permission === 'secrets')
    ) {
      const detail = `plugin '${plugin.id}' does not ask for the secrets permission`;
      fail('bad_request', detail, { kind: 'malformed_request', detail });
    }
    if (str(p, 'key') === 'forbidden') {
      const detail = 'the key is refused';
      fail('bad_request', detail, { kind: 'malformed_request', detail });
    }
    return ok();
  },
  'plugin.run': (p) => {
    const plugin = guestOf(str(p, 'plugin'));
    const command = str(p, 'command');
    if (!plugin.commands.some((declared) => declared.name === command)) {
      const detail = `no command '${command}'`;
      fail('bad_request', detail, { kind: 'plugin_invalid', detail });
    }
    return runPlan({
      id: jobIdOf(p, 'plugin-run'),
      channel: 'plugin.run',
      ticks: ['Checking', 'Restarting', 'Verifying'].map((message, index) => ({
        current: index + 1,
        total: 3,
        message,
      })),
      done: () => ({}),
    });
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
    const id = guestOf(str(p, 'id')).id;
    const dependents = plugins
      .filter((plugin) => plugin.requires.includes(id))
      .map((plugin) => plugin.id);
    if (dependents.length > 0) required(id, dependents);
    plugins = plugins.filter((plugin) => plugin.id !== id);
    return ok();
  },
};
