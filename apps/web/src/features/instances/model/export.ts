import type { ExportEntry, ExportTree } from '@/api/instance';
import { m } from '@/paraglide/messages.js';

export interface ExportNode {
  name: string;
  path: string;
  size: number;
  files: number;
  children: ExportNode[] | null;
}

export type CheckState = 'checked' | 'unchecked' | 'mixed';

export interface Picked {
  count: number;
  size: number;
}

const FORMAT_HINTS: Record<string, () => string> = {
  mrpack: m['app.instances.export.format.mrpack'],
  prism: m['app.instances.export.format.prism'],
  hestia: m['app.instances.export.format.hestia'],
};

export function formatHint(id: string): string | undefined {
  return FORMAT_HINTS[id]?.();
}

export function buildTree(entries: readonly ExportEntry[]): ExportNode[] {
  const root: ExportNode = {
    name: '',
    path: '',
    size: 0,
    files: 0,
    children: [],
  };
  for (const entry of entries) {
    const parts = entry.path.split('/');
    let node = root;
    node.size += entry.size;
    node.files += 1;
    parts.forEach((name, index) => {
      const path = parts.slice(0, index + 1).join('/');
      const leaf = index === parts.length - 1;
      const children = node.children ?? [];
      let child = children.find((candidate) => candidate.name === name);
      if (!child) {
        child = {
          name,
          path,
          size: 0,
          files: 0,
          children: leaf ? null : [],
        };
        children.push(child);
      }
      child.size += entry.size;
      child.files += 1;
      node = child;
    });
  }
  sortNodes(root.children ?? []);
  return root.children ?? [];
}

function sortNodes(nodes: ExportNode[]) {
  nodes.sort(
    (a, b) =>
      Number(a.children === null) - Number(b.children === null) ||
      a.name.localeCompare(b.name),
  );
  for (const node of nodes) if (node.children) sortNodes(node.children);
}

export function initialSelection(tree: ExportTree): Set<string> {
  return new Set(
    tree.entries
      .filter(
        (entry) =>
          !tree.unchecked.some(
            (prefix) =>
              entry.path === prefix || entry.path.startsWith(`${prefix}/`),
          ),
      )
      .map((entry) => entry.path),
  );
}

export function pickedByFolder(
  entries: readonly ExportEntry[],
  selected: ReadonlySet<string>,
): Map<string, Picked> {
  const picked = new Map<string, Picked>();
  for (const entry of entries) {
    if (!selected.has(entry.path)) continue;
    const parts = entry.path.split('/');
    for (let index = 0; index < parts.length; index += 1) {
      const path = parts.slice(0, index).join('/');
      const current = picked.get(path) ?? { count: 0, size: 0 };
      picked.set(path, {
        count: current.count + 1,
        size: current.size + entry.size,
      });
    }
  }
  return picked;
}

export function checkState(
  node: ExportNode,
  selected: ReadonlySet<string>,
  picked: ReadonlyMap<string, Picked>,
): CheckState {
  if (node.children === null) {
    return selected.has(node.path) ? 'checked' : 'unchecked';
  }
  const count = picked.get(node.path)?.count ?? 0;
  if (count === 0) return 'unchecked';
  return count === node.files ? 'checked' : 'mixed';
}

function filesUnder(node: ExportNode): string[] {
  return node.children === null
    ? [node.path]
    : node.children.flatMap(filesUnder);
}

export function toggleNode(
  node: ExportNode,
  on: boolean,
  selected: ReadonlySet<string>,
): Set<string> {
  const next = new Set(selected);
  for (const path of filesUnder(node)) {
    if (on) next.add(path);
    else next.delete(path);
  }
  return next;
}

export function includedPaths(
  nodes: readonly ExportNode[],
  selected: ReadonlySet<string>,
  picked: ReadonlyMap<string, Picked>,
): string[] {
  return nodes.flatMap((node) => {
    const state = checkState(node, selected, picked);
    if (state === 'checked') return [node.path];
    if (state === 'mixed' && node.children) {
      return includedPaths(node.children, selected, picked);
    }
    return [];
  });
}

const RESERVED = /^(con|prn|aux|nul|com\d|lpt\d)$/i;

export function archiveName(name: string, extension: string) {
  const cleaned = [...name]
    .filter((char) => char.charCodeAt(0) > 0x1f && !'\\/:*?"<>|'.includes(char))
    .join('')
    .replace(/[. ]+$/, '')
    .trim();
  const safe = cleaned && !RESERVED.test(cleaned) ? cleaned : 'instance';
  return `${safe}.${extension}`;
}

export function withExtension(path: string, extension: string) {
  return path.toLowerCase().endsWith(`.${extension}`)
    ? path
    : `${path}.${extension}`;
}
