import type { FileEntry } from '@/api/server';
import { matchesQuery } from '@/lib/matches-query';

import { joinPath } from './files';

export type FileSortKey = 'name' | 'size' | 'modified';

export interface FileSort {
  key: FileSortKey;
  descending: boolean;
}

export interface FileNode extends FileEntry {
  path: string;
  depth: number;
  expanded: boolean;
}

export interface FileNote {
  folder: string;
  depth: number;
  error: unknown;
}

export type TreeRow = { node: FileNode } | { note: FileNote };

export interface FolderState {
  files: FileEntry[] | undefined;
  error: unknown;
}

const collator = new Intl.Collator(undefined, {
  numeric: true,
  sensitivity: 'base',
});

const byName = (a: FileEntry, b: FileEntry) => collator.compare(a.name, b.name);

const compare: Record<FileSortKey, (a: FileEntry, b: FileEntry) => number> = {
  name: byName,
  size: (a, b) => a.size - b.size,
  modified: (a, b) =>
    Date.parse(a.modified ?? '1970') - Date.parse(b.modified ?? '1970'),
};

function sortFiles(files: FileEntry[], { key, descending }: FileSort) {
  const direction = descending ? -1 : 1;
  return [...files].sort(
    (a, b) =>
      Number(b.directory) - Number(a.directory) ||
      direction * compare[key](a, b) ||
      byName(a, b),
  );
}

export function treeRows(
  folders: ReadonlyMap<string, FolderState>,
  expanded: readonly string[],
  sort: FileSort,
  query: string,
): TreeRow[] {
  const searching = query.trim() !== '';

  const walk = (folder: string, depth: number): TreeRow[] => {
    const { files, error } = folders.get(folder) ?? {};
    if (!files || (files.length === 0 && depth > 0)) {
      return searching || (!files && !error)
        ? []
        : [{ note: { folder, depth, error: files ? null : error } }];
    }
    return sortFiles(files, sort).flatMap((file) => {
      const path = joinPath(folder, file.name);
      const open = file.directory && expanded.includes(path);
      const children = open ? walk(path, depth + 1) : [];
      if (searching && !children.length && !matchesQuery(query, file.name)) {
        return [];
      }
      return [{ node: { ...file, path, depth, expanded: open } }, ...children];
    });
  };

  return walk('', 0);
}

export function treeNodes(rows: TreeRow[]): FileNode[] {
  return rows.flatMap((row) => ('node' in row ? [row.node] : []));
}
