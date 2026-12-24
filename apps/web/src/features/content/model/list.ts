import type { ContentKind, Folder } from '@/api/content';
import type { FilterOption } from '@/components/filter-menu';
import { matchesQuery } from '@/lib/matches-query';
import { m } from '@/paraglide/messages.js';

import type { InstalledFile, PendingUpdate } from '../queries/files';
import type { PendingInstall } from '../queries/installs';
import type { AvailableUpdate, SavedWorld } from './host';
import { fileKey, kindLabel } from './kinds';

export type ContentFilter = ContentKind | 'updates' | 'disabled';

export type ContentItem =
  | { type: 'pending'; key: string; kind: ContentKind; pending: PendingInstall }
  | {
      type: 'file';
      key: string;
      kind: ContentKind;
      file: InstalledFile;
      update: AvailableUpdate | undefined;
    }
  | { type: 'world'; key: string; kind: 'world'; world: SavedWorld };

export type FileItem = Extract<ContentItem, { type: 'file' }>;
export type WorldItem = Extract<ContentItem, { type: 'world' }>;

const STATES: ContentFilter[] = ['updates', 'disabled'];

const stateLabel = {
  updates: m['app.content.quick.updates'],
  disabled: m['app.content.quick.disabled'],
};

export const itemKey = ({ key }: ContentItem) => key;

export const isSettled = ({ type }: ContentItem) => type !== 'pending';

export const isFile = (item: ContentItem): item is FileItem =>
  item.type === 'file';

export const isWorld = (item: ContentItem): item is WorldItem =>
  item.type === 'world';

export function contentItems(
  pending: PendingInstall[],
  files: InstalledFile[],
  updates: Map<string, AvailableUpdate>,
  worlds: SavedWorld[],
): ContentItem[] {
  return [
    ...pending.map(
      (item): ContentItem => ({
        type: 'pending',
        key: `pending:${item.key}`,
        kind: item.folder.kind,
        pending: item,
      }),
    ),
    ...files.map((file): ContentItem => {
      const key = fileKey(file.folder, file.fileName);
      return {
        type: 'file',
        key,
        kind: file.folder.kind,
        file,
        update: updates.get(key),
      };
    }),
    ...worlds.map(
      (world): ContentItem => ({
        type: 'world',
        key: `world:${world.name}`,
        kind: 'world',
        world,
      }),
    ),
  ];
}

function names(item: ContentItem): string[] {
  switch (item.type) {
    case 'pending':
      return [item.pending.title];
    case 'file':
      return [item.file.name, item.file.fileName];
    case 'world':
      return [item.world.name];
  }
}

function accepts(item: ContentItem, filter: ContentFilter): boolean {
  if (filter === 'updates') return isFile(item) && item.update !== undefined;
  if (filter === 'disabled') return isFile(item) && !item.file.enabled;
  return item.kind === filter;
}

export function searchItems(items: ContentItem[], query: string) {
  return items.filter((item) => matchesQuery(query, ...names(item)));
}

export function filterItems(items: ContentItem[], filters: ContentFilter[]) {
  const states = filters.filter((filter) => STATES.includes(filter));
  const kinds = filters.filter((filter) => !STATES.includes(filter));
  return items.filter(
    (item) =>
      states.every((filter) => accepts(item, filter)) &&
      (kinds.length === 0 || kinds.some((filter) => accepts(item, filter))),
  );
}

export function filterOptions(
  items: ContentItem[],
  kinds: ContentKind[],
): FilterOption<ContentFilter>[] {
  const count = (filter: ContentFilter) =>
    items.filter((item) => accepts(item, filter)).length;
  return [
    ...(kinds.length > 1 ? kinds : []).map((kind) => ({
      id: kind,
      label: kindLabel[kind](),
      count: count(kind),
      group: 'kind',
    })),
    ...(['updates', 'disabled'] as const).map((state) => ({
      id: state,
      label: stateLabel[state](),
      count: count(state),
      group: 'state',
    })),
  ];
}

export function pendingUpdates(items: FileItem[]): PendingUpdate[] {
  return items.flatMap(({ file, update }) =>
    update
      ? [
          {
            folder: file.folder,
            request: {
              provider: update.provider,
              projectId: update.projectId,
              versionId: update.versionId,
            },
          },
        ]
      : [],
  );
}

export function sameFolder(a: Folder, b: Folder): boolean {
  return a.kind === b.kind && (a.world ?? null) === (b.world ?? null);
}
