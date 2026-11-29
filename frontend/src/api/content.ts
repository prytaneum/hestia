import { call } from './core/ipc';
import { type JobRun, runJob } from './core/jobs';
import type {
  ContentAddItem,
  ContentAddSpec,
  ContentDone,
  ContentInspectResult,
  ContentKind,
  ContentListResult,
  ContentMatch,
  ContentProject,
  ContentSource,
  ContentUpdate,
  ContentVersion,
  EntryUpdates,
  ResolvedUrl,
  SearchQuery,
  SearchResult,
  VersionQuery,
} from './types/content';
import type { EntryTarget } from './types/error';

export type ContentAddInput = Partial<Omit<ContentAddSpec, 'items'>> & {
  items: Partial<ContentAddItem>[];
};

export function sources(): Promise<ContentSource[]> {
  return call('content.sources');
}

export function search(query: Partial<SearchQuery>): Promise<SearchResult> {
  return call('content.search', query);
}

export function project(
  projectId: string,
  source = '',
): Promise<ContentProject> {
  return call('content.project', { source, project: projectId });
}

export function resolveUrl(url: string): Promise<ResolvedUrl> {
  return call('content.resolve_url', { url });
}

export function versions(
  query: Partial<VersionQuery>,
): Promise<ContentVersion[]> {
  return call('content.versions', query);
}

export const LOCAL_SOURCE = 'file';

export function inspect(path: string): Promise<ContentInspectResult> {
  return call('content.inspect', { path });
}

export function add(
  target: EntryTarget,
  spec: ContentAddInput,
  job: JobRun,
): Promise<ContentDone> {
  return runJob(`${target.kind}.content.add`, { target, ...spec }, job);
}

export function list(
  target: EntryTarget,
  kind: ContentKind,
): Promise<ContentListResult> {
  return call(`${target.kind}.content.list`, { target, kind });
}

export async function remove(
  target: EntryTarget,
  kind: ContentKind,
  items: string[],
  worlds: string[] = [],
): Promise<void> {
  await call(`${target.kind}.content.remove`, { target, kind, items, worlds });
}

export function update(
  target: EntryTarget,
  kind: ContentKind,
  items: string[],
  path: string,
  job: JobRun,
): Promise<ContentDone> {
  return runJob(
    `${target.kind}.content.update`,
    { target, kind, items, path },
    job,
  );
}

export async function enable(
  target: EntryTarget,
  kind: ContentKind,
  item: string,
  enabled: boolean,
  worlds: string[] = [],
): Promise<void> {
  await call(`${target.kind}.content.enable`, {
    target,
    kind,
    item,
    enabled,
    worlds,
  });
}

export function checkUpdates(
  target: EntryTarget,
  kind: ContentKind,
  refresh = false,
): Promise<ContentUpdate[]> {
  return call(`${target.kind}.content.check_updates`, {
    target,
    kind,
    refresh,
  });
}

export function availableUpdates(
  kind: EntryTarget['kind'],
): Promise<EntryUpdates[]> {
  return call(`${kind}.content.available_updates`);
}

export async function hold(
  target: EntryTarget,
  kind: ContentKind,
  item: string,
  held: boolean,
): Promise<void> {
  await call(`${target.kind}.content.hold`, { target, kind, item, held });
}

export function matches(
  target: EntryTarget,
  kind: ContentKind,
  item: string,
): Promise<ContentMatch[]> {
  return call(`${target.kind}.content.matches`, { target, kind, item });
}

export function setVersion(
  target: EntryTarget,
  kind: ContentKind,
  item: string,
  version: string,
  source: string,
  job: JobRun,
): Promise<ContentDone> {
  return runJob(
    `${target.kind}.content.set_version`,
    { target, kind, item, version, source },
    job,
  );
}
