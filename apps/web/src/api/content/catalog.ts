import { members } from '../core/members';
import { client } from '../core/transport';
import type {
  Category,
  Channel,
  ContentKind,
  ContentTarget,
  Environment,
  KeyStatus,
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
  KeyStatus,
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
