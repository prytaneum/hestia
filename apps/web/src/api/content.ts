import { client, type Unlisten } from './client';
import type { LoaderKind } from './instance';
import type { Page, Paginated } from './pagination';

export const CONTENT_KINDS = [
  'mod',
  'resource_pack',
  'shader_pack',
  'data_pack',
  'world',
  'modpack',
] as const;

export type ContentKind = (typeof CONTENT_KINDS)[number];

export const PROVIDERS = ['modrinth', 'curseforge'] as const;

export type ProviderId = (typeof PROVIDERS)[number];

export const CHANNELS = ['release', 'beta', 'alpha'] as const;

export type Channel = (typeof CHANNELS)[number];

export const SORTS = [
  'relevance',
  'downloads',
  'follows',
  'newest',
  'updated',
] as const;

export type Sort = (typeof SORTS)[number];

export const ENVIRONMENTS = ['client', 'server'] as const;

export type Environment = (typeof ENVIRONMENTS)[number];

export interface Folder {
  kind: ContentKind;
  world?: string;
}

export interface Target {
  gameVersion?: string;
  loader?: LoaderKind;
}

export interface ProviderInfo {
  id: ProviderId;
  kinds: ContentKind[];
  available: boolean;
  environment: boolean;
}

export interface Category {
  id: string;
  name: string;
  group: string | null;
}

export interface ProjectDetails {
  body: string;
  format: 'markdown' | 'html';
  sourceUrl: string | null;
  issuesUrl: string | null;
  wikiUrl: string | null;
  discordUrl: string | null;
  categories: string[];
  followers: number | null;
  updated: string | null;
  license: string | null;
}

export interface Project {
  provider: ProviderId;
  kind: ContentKind;
  id: string;
  slug: string;
  title: string;
  summary: string;
  author: string | null;
  iconUrl: string | null;
  downloads: number;
  url: string;
}

export interface Version {
  provider: ProviderId;
  projectId: string;
  id: string;
  number: string;
  channel: Channel;
  published: string;
  gameVersions: string[];
  loaders: string[];
  file: {
    name: string;
    url: string | null;
    size: number;
    sha1: string | null;
  };
}

export interface Source {
  provider: ProviderId;
  projectId: string;
  versionId: string;
  title: string;
  version: string;
  iconUrl: string | null;
  url: string;
}

export interface ContentFile {
  fileName: string;
  name: string;
  enabled: boolean;
  size: number;
  source: Source | null;
}

export interface SearchQuery {
  provider: ProviderId;
  kinds: ContentKind[];
  text: string;
  target: Target;
  sort: Sort;
  categories: string[];
  environment: Environment | null;
  page: Page;
}

export interface InstallRequest {
  provider: ProviderId;
  projectId: string;
  versionId?: string;
}

export interface InstallReport {
  installed: string[];
  missing: string[];
}

export interface Planned {
  projectId: string;
  title: string;
  iconUrl: string | null;
  version: string;
}

export interface Imported {
  name: string;
  kind: ContentKind;
  source: Source | null;
}

export interface Update {
  fileName: string;
  version: Version;
}

export interface World {
  name: string;
  lastPlayed: string | null;
  icon: string | null;
}

export interface KeyStatus {
  builtIn: boolean;
  custom: boolean;
}

export interface InstallProgressEvent {
  instanceId: string;
  projectId: string;
  done: number;
  total: number;
}

export interface InstallPlannedEvent {
  instanceId: string;
  projectId: string;
  items: Planned[];
}

const INSTALL_PROGRESS_EVENT = 'content:install-progress';
const INSTALL_PLANNED_EVENT = 'content:install-planned';

export const contentApi = {
  providers: () => client.call<ProviderInfo[]>('plugin:content|providers'),
  search: (query: SearchQuery) =>
    client.call<Paginated<Project>>('plugin:content|search', { query }),
  categories: (provider: ProviderId, kind: ContentKind) =>
    client.call<Category[]>('plugin:content|categories', { provider, kind }),
  details: (provider: ProviderId, projectId: string) =>
    client.call<ProjectDetails>('plugin:content|project_details', {
      provider,
      projectId,
    }),
  versions: (
    provider: ProviderId,
    projectId: string,
    kind: ContentKind,
    target: Target,
  ) =>
    client.call<Version[]>('plugin:content|versions', {
      provider,
      projectId,
      kind,
      target,
    }),
  kinds: (instanceId: string) =>
    client.call<ContentKind[]>('plugin:content|content_kinds', { instanceId }),
  list: (instanceId: string, folder: Folder) =>
    client.call<ContentFile[]>('plugin:content|list_content', {
      instanceId,
      folder,
    }),
  install: (instanceId: string, folder: Folder, request: InstallRequest) =>
    client.call<InstallReport>('plugin:content|install_content', {
      instanceId,
      folder,
      request,
    }),
  importFile: (instanceId: string, path: string, world?: string) =>
    client.call<Imported>('plugin:content|import_file', {
      instanceId,
      path,
      world: world ?? null,
    }),
  toggle: (
    instanceId: string,
    folder: Folder,
    fileName: string,
    enabled: boolean,
  ) =>
    client.call<string>('plugin:content|toggle', {
      instanceId,
      folder,
      fileName,
      enabled,
    }),
  remove: (instanceId: string, folder: Folder, fileName: string) =>
    client.call<void>('plugin:content|remove_file', {
      instanceId,
      folder,
      fileName,
    }),
  updates: (instanceId: string, folder: Folder) =>
    client.call<Update[]>('plugin:content|content_updates', {
      instanceId,
      folder,
    }),
  worlds: (instanceId: string) =>
    client.call<World[]>('plugin:content|worlds', { instanceId }),
  removeWorld: (instanceId: string, world: string) =>
    client.call<void>('plugin:content|remove_world', { instanceId, world }),
  backupWorld: (instanceId: string, world: string) =>
    client.call<string>('plugin:content|backup_world', { instanceId, world }),
  openFolder: (instanceId: string, folder: Folder) =>
    client.call<void>('plugin:content|open_content_folder', {
      instanceId,
      folder,
    }),
  curseforgeKey: () => client.call<KeyStatus>('plugin:content|curseforge_key'),
  setCurseforgeKey: (key: string | null) =>
    client.call<void>('plugin:content|set_curseforge_key', { key }),
  onInstallProgress: (
    handler: (event: InstallProgressEvent) => void,
  ): Promise<Unlisten> =>
    client.listen<InstallProgressEvent>(INSTALL_PROGRESS_EVENT, handler),
  onInstallPlanned: (
    handler: (event: InstallPlannedEvent) => void,
  ): Promise<Unlisten> =>
    client.listen<InstallPlannedEvent>(INSTALL_PLANNED_EVENT, handler),
};
