import type { QueryKey } from '@tanstack/react-query';
import type {
  ContentKind,
  Edition,
  EntryKind,
  EntryTarget,
  SearchQuery,
  VersionQuery,
} from '../api';

export const FOOTPRINT = 'footprint';

export const PLUGIN_CATALOGUE = 'plugin-catalogue';

function entryKeys<R extends 'servers' | 'instances'>(
  root: R,
  kind: EntryKind,
) {
  const all = [root] as const;
  const detail = (id: string) => [...all, 'detail', id] as const;
  const content = (id: string) => [...detail(id), 'content'] as const;
  return {
    all,
    list: () => [...all, 'list'] as const,
    flavors: () => [...all, 'flavors'] as const,
    versions: (edition: Edition, flavor: string) =>
      [...all, 'versions', edition, flavor] as const,
    loaders: (edition: Edition, flavor: string, version: string) =>
      [...all, 'loaders', edition, flavor, version] as const,
    detail,
    info: (id: string) => [FOOTPRINT, kind, id] as const,
    config: (id: string) => [...detail(id), 'config'] as const,
    content,
    contentList: (id: string, contentKind: ContentKind) =>
      [...content(id), contentKind] as const,
    contentUpdates: (id: string, contentKind: ContentKind) =>
      [...content(id), 'updates', contentKind] as const,
    contentMatches: (id: string, contentKind: ContentKind, item: string) =>
      [...content(id), 'matches', contentKind, item] as const,
    modpack: (id: string) => [...detail(id), 'modpack'] as const,
  };
}

export const keys = {
  app: {
    all: ['app'] as const,
    info: () => [...keys.app.all, 'info'] as const,
  },
  daemon: {
    all: ['daemon'] as const,
    status: () => [...keys.daemon.all, 'status'] as const,
  },
  plugins: {
    all: ['plugins'] as const,
    list: () => [...keys.plugins.all, 'list'] as const,
    detail: (id: string) => [...keys.plugins.all, 'detail', id] as const,
    grant: (id: string) => [...keys.plugins.detail(id), 'grant'] as const,
    icon: (id: string) => [...keys.plugins.detail(id), 'icon'] as const,
    readme: (id: string) => [...keys.plugins.detail(id), 'readme'] as const,
    ui: (id: string) => [...keys.plugins.detail(id), 'ui'] as const,
    badges: () => [...keys.plugins.all, 'badges'] as const,
    hello: () => [...keys.plugins.all, 'ui-hello'] as const,
    repositories: () => [...keys.plugins.all, 'repositories'] as const,
    updates: () => [...keys.plugins.all, 'updates'] as const,
    repositoryMutations: ['plugin-repository'] as const,
    installMutations: ['plugin-install'] as const,
  },
  pluginCatalogue: {
    all: [PLUGIN_CATALOGUE] as const,
    browse: () => [...keys.pluginCatalogue.all, 'browse'] as const,
    readme: (repository: string, id: string) =>
      [...keys.pluginCatalogue.all, 'readme', repository, id] as const,
  },
  host: {
    all: ['host'] as const,
    info: () => [...keys.host.all, 'info'] as const,
  },
  net: {
    all: ['net'] as const,
    status: () => [...keys.net.all, 'status'] as const,
  },
  config: {
    all: ['config'] as const,
    list: () => [...keys.config.all, 'list'] as const,
    value: (key: string) => [...keys.config.all, 'value', key] as const,
  },
  prefs: {
    all: ['prefs'] as const,
    list: () => [...keys.prefs.all, 'list'] as const,
  },
  cache: {
    all: ['cache'] as const,
    info: () => [...keys.cache.all, 'info'] as const,
  },
  accounts: {
    all: ['accounts'] as const,
    list: () => [...keys.accounts.all, 'list'] as const,
  },
  java: {
    all: ['java'] as const,
    releases: () => [...keys.java.all, 'releases'] as const,
    runtimes: () => [...keys.java.all, 'runtimes'] as const,
  },
  servers: {
    ...entryKeys('servers', 'server'),
    ping: (id: string) => [...keys.servers.detail(id), 'ping'] as const,
    logs: (id: string, tail?: number) =>
      [...keys.servers.detail(id), 'logs', tail ?? null] as const,
    properties: (id: string) =>
      [...keys.servers.config(id), 'properties'] as const,
    backups: (id: string) => [...keys.servers.detail(id), 'backups'] as const,
    worlds: (id: string) => [...keys.servers.detail(id), 'worlds'] as const,
    complete: (id: string, line: string) =>
      [...keys.servers.detail(id), 'complete', line] as const,
    tasks: (id: string) => [...keys.servers.detail(id), 'tasks'] as const,
    files: (id: string) => [...keys.servers.detail(id), 'files'] as const,
    fileList: (id: string, path: string) =>
      [...keys.servers.files(id), 'list', path] as const,
    fileContent: (id: string, path: string) =>
      [...keys.servers.files(id), 'content', path] as const,
  },
  transfer: {
    all: ['transfer'] as const,
    formats: () => ['transfer', 'formats'] as const,
    archive: (path: string) => ['transfer', 'archive', path] as const,
  },
  instances: {
    ...entryKeys('instances', 'instance'),
    recent: () => ['instances', 'recent'] as const,
    worlds: (id: string) => [...keys.instances.detail(id), 'worlds'] as const,
    servers: (id: string) => [...keys.instances.detail(id), 'servers'] as const,
    serverStatuses: () => ['minecraft', 'ping'] as const,
    serverStatus: (address: string) =>
      [...keys.instances.serverStatuses(), address] as const,
    logs: (id: string, session?: string, tail?: number) =>
      [
        ...keys.instances.detail(id),
        'logs',
        session ?? null,
        tail ?? null,
      ] as const,
    exportContents: (id: string) =>
      [...keys.instances.detail(id), 'export-contents'] as const,
  },
  content: {
    all: ['content'] as const,
    sources: () => [...keys.content.all, 'sources'] as const,
    search: (query: Partial<SearchQuery>) =>
      [...keys.content.all, 'search', query] as const,
    searchPaged: (kinds: ContentKind[], query: string, source: string) =>
      [...keys.content.all, 'search', 'paged', source, kinds, query] as const,
    project: (source: string, project: string) =>
      [...keys.content.all, 'project', source, project] as const,
    url: (url: string) => [...keys.content.all, 'url', url] as const,
    versions: (query: Partial<VersionQuery>) =>
      [...keys.content.all, 'versions', query] as const,
    available: (kind?: EntryKind) =>
      [
        ...keys.content.all,
        'available-updates',
        ...(kind ? [kind] : []),
      ] as const,
  },
  skins: {
    all: ['skins'] as const,
    list: (account: string) => [...keys.skins.all, 'list', account] as const,
  },
  screenshots: {
    all: ['screenshots'] as const,
    list: (instance: string) =>
      [...keys.screenshots.all, 'list', instance] as const,
  },
  sync: {
    all: ['sync'] as const,
    config: () => [...keys.sync.all, 'config'] as const,
    status: () => [...keys.sync.all, 'status'] as const,
    options: () => [...keys.sync.all, 'options'] as const,
    sources: (unit: string) => [...keys.sync.all, 'sources', unit] as const,
  },
};

export function entryScope(kind: EntryKind) {
  return kind === 'server' ? keys.servers : keys.instances;
}

export function entryTarget(kind: EntryKind, id: string): EntryTarget {
  return { kind, entry: id };
}

export function scopedToEntry(key: QueryKey): boolean {
  const [root, second] = key;
  if (root === FOOTPRINT) return true;
  return (
    (root === 'servers' || root === 'instances' || root === 'plugins') &&
    second === 'detail'
  );
}
