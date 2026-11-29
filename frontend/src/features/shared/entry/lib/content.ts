import type { ReactNode } from 'react';
import type {
  ContentKind,
  ContentVersion,
  InstalledContent,
  UntrackedFile,
} from '@/api';
import type { Job } from '@/queries';

export interface EntryTarget {
  kind: 'server' | 'instance';
  id: string;
  flavor: string;
  gameVersion: string;
}

const CONTENT_JOBS = [
  'server.content.add',
  'server.content.update',
  'instance.content.add',
  'instance.content.update',
];

export const contentBusy = (jobs: Job[]): boolean =>
  jobs.some(
    (job) => job.status === 'running' && CONTENT_JOBS.includes(job.channel),
  );

export const installedRef = (i: InstalledContent) => i.projectId || i.filename;

export const filterContent = (
  items: InstalledContent[],
  kind: ContentKind | undefined,
  search: string,
): InstalledContent[] => {
  const q = search.trim().toLowerCase();
  return items.filter(
    (i) =>
      (!kind || i.kind === kind) &&
      (!q ||
        i.title.toLowerCase().includes(q) ||
        i.filename.toLowerCase().includes(q)),
  );
};

export const filterUntracked = (
  files: UntrackedFile[],
  search: string,
): UntrackedFile[] => {
  const q = search.trim().toLowerCase();
  return files.filter((file) => !q || file.name.toLowerCase().includes(q));
};

export const rowKey = (i: InstalledContent) => `${i.kind}:${i.filename}`;

export interface ContentOrigin {
  scope: 'modpack';
  key: string;
}

export const parseOrigin = (origin: string): ContentOrigin | null => {
  const sep = origin.indexOf(':');
  return origin.slice(0, sep) === 'modpack'
    ? { scope: 'modpack', key: origin.slice(sep + 1) }
    : null;
};

export const worldName = (world: string) => world.split('/').pop() ?? world;

export const packWorlds = (
  item: InstalledContent,
  entryWorlds: string[],
): string[] =>
  item.worlds.length > 0 ? item.worlds.map(worldName) : entryWorlds;

export const worldEnabled = (item: InstalledContent, world: string): boolean =>
  item.enabled && !item.disabledWorlds.map(worldName).includes(world);

export const kindLoaders = (kind: ContentKind, flavor: string): string[] =>
  kind === 'mod' || kind === 'plugin'
    ? [flavor]
    : kind === 'data_pack'
      ? ['datapack']
      : [];

export interface ContentBatch {
  kind: ContentKind;
  items: string[];
}

export const contentBatches = (rows: InstalledContent[]): ContentBatch[] => {
  const batches: ContentBatch[] = [];
  for (const row of rows) {
    const batch = batches.find((candidate) => candidate.kind === row.kind);
    if (batch) batch.items.push(installedRef(row));
    else batches.push({ kind: row.kind, items: [installedRef(row)] });
  }
  return batches;
};

export interface ContentHandlers {
  onEnable: (
    item: InstalledContent,
    enabled: boolean,
    worlds?: string[],
  ) => void;
  onRemove: (item: InstalledContent, worlds?: string[]) => void;
  onUpdate: (item: InstalledContent) => void;
  onUpdateFromFile: (item: InstalledContent) => void;
  onSetVersion: (item: InstalledContent, version: ContentVersion) => void;
  onHold: (item: InstalledContent, held: boolean) => void;
  onRemoveMany: (rows: InstalledContent[]) => void;
  onUpdateMany: (rows: InstalledContent[]) => void;
}

export interface SectionProps {
  entry: EntryTarget;
  kinds: ContentKind[];
  kind?: ContentKind;
  onKindChange: (kind?: ContentKind) => void;
  action?: ReactNode;
}
