import type { Page, Paginated } from '../core/pagination';
import { client } from '../core/transport';
import type { LoaderKind } from '../instance';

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

export interface ContentTarget {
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

export interface ProjectVersion {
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

export interface SearchQuery {
  provider: ProviderId;
  kinds: ContentKind[];
  text: string;
  target: ContentTarget;
  sort: Sort;
  categories: string[];
  environment: Environment | null;
  page: Page;
}

export interface KeyStatus {
  builtIn: boolean;
  custom: boolean;
}

export const catalogApi = {
  providers: () => client.call<ProviderInfo[]>('content', 'providers'),
  search: (query: SearchQuery) =>
    client.call<Paginated<Project>>('content', 'search', { query }),
  categories: (provider: ProviderId, kind: ContentKind) =>
    client.call<Category[]>('content', 'categories', { provider, kind }),
  details: (provider: ProviderId, projectId: string) =>
    client.call<ProjectDetails>('content', 'project_details', {
      provider,
      projectId,
    }),
  versions: (
    provider: ProviderId,
    projectId: string,
    kind: ContentKind,
    target: ContentTarget,
  ) =>
    client.call<ProjectVersion[]>('content', 'versions', {
      provider,
      projectId,
      kind,
      target,
    }),
  curseforgeKey: () => client.call<KeyStatus>('content', 'curseforge_key'),
  setCurseforgeKey: (key: string | null) =>
    client.call<void>('content', 'set_curseforge_key', { key }),
};
