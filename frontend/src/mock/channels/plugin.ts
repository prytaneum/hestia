import type { PluginInfo, RepositoryInfo } from '@/api/types';

import { bool, type ChannelHandlers, fail, ok, str } from '../support';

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
    optional: [],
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

const set = (id: string, state: PluginInfo['state']): PluginInfo => {
  const next = { ...find(id), state };
  plugins = plugins.map((plugin) => (plugin.id === id ? next : plugin));
  return next;
};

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

let repositories: RepositoryInfo[] = [
  {
    id: 'hestia-official',
    url: 'https://plugins.hestia.example/index.json',
    signer: 'a1b2c3d4e5f60718293a4b5c6d7e8f90a1b2c3d4e5f60718293a4b5c6d7e8f90',
  },
];

const fingerprintOf = (key: string): string =>
  Array.from(key.padEnd(64, '0'), (char) =>
    (char.charCodeAt(0) % 16).toString(16),
  )
    .join('')
    .slice(0, 64);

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
    const key = str(p, 'key');
    if (!key.startsWith('RW')) {
      fail('bad_request', 'plugin not trusted: the index does not verify', {
        kind: 'plugin_untrusted',
        detail: 'the index does not verify under the key',
      });
    }
    const added = { id, url: str(p, 'url'), signer: fingerprintOf(key) };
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
