import { members } from '../core/members';
import { client } from '../core/transport';
import { request } from '../daemon';
import type {
  Category,
  Channel,
  ContentKind,
  ContentTarget,
  Environment,
  Paginated,
  Project,
  ProjectDetails,
  ProjectVersion,
  ProviderId,
  ProviderInfo,
  SearchQuery,
  Sort,
} from '../generated/desktop';

export type {
  Category,
  Channel,
  ContentKind,
  ContentTarget,
  Environment,
  Project,
  ProjectDetails,
  ProjectVersion,
  ProviderId,
  ProviderInfo,
  SearchQuery,
  Sort,
} from '../generated/desktop';

export const CHANNELS = members<Channel>({
  release: true,
  beta: true,
  alpha: true,
});

export const SORTS = members<Sort>({
  relevance: true,
  downloads: true,
  follows: true,
  newest: true,
  updated: true,
});

export const ENVIRONMENTS = members<Environment>({
  client: true,
  server: true,
});

export interface Catalog {
  providers: () => Promise<ProviderInfo[]>;
  search: (query: SearchQuery) => Promise<Paginated<Project>>;
  categories: (provider: ProviderId, kind: ContentKind) => Promise<Category[]>;
  details: (provider: ProviderId, projectId: string) => Promise<ProjectDetails>;
  versions: (
    provider: ProviderId,
    projectId: string,
    kind: ContentKind,
    target: ContentTarget,
  ) => Promise<ProjectVersion[]>;
  setKey: (provider: ProviderId, key: string | null) => Promise<unknown>;
}

const appCatalog: Catalog = {
  providers: () => client.call('content', 'providers'),
  search: (query) => client.call('content', 'search', { query }),
  categories: (provider, kind) =>
    client.call('content', 'categories', { provider, kind }),
  details: (provider, projectId) =>
    client.call('content', 'project_details', { provider, projectId }),
  versions: (provider, projectId, kind, target) =>
    client.call('content', 'versions', { provider, projectId, kind, target }),
  setKey: (provider, key) =>
    client.call('content', 'set_provider_key', { provider, key }),
};

const remoteCatalog = (remote: string): Catalog => ({
  providers: () => request(remote, 'GET /v1/catalog/providers', {}),
  search: (query) => request(remote, 'POST /v1/catalog/search', {}, query),
  categories: (provider, kind) =>
    request(remote, 'GET /v1/catalog/providers/{provider}/categories', {
      provider,
      kind,
    }),
  details: (provider, project) =>
    request(remote, 'GET /v1/catalog/providers/{provider}/projects/{project}', {
      provider,
      project,
    }),
  versions: (provider, projectId, kind, target) =>
    request(
      remote,
      'POST /v1/catalog/versions',
      {},
      { provider, projectId, kind, target },
    ),
  setKey: (provider, key) =>
    key === null
      ? request(remote, 'DELETE /v1/catalog/providers/{provider}/key', {
          provider,
        })
      : request(
          remote,
          'POST /v1/catalog/providers/{provider}/key',
          { provider },
          { key },
        ),
});

export const catalogOf = (remote: string | null): Catalog =>
  remote === null ? appCatalog : remoteCatalog(remote);

export const shareProviderKey = (provider: ProviderId, remote: string) =>
  client.call<void>('content', 'share_provider_key', { provider, remote });
