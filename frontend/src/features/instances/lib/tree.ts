import type { ArchiveEntry } from '@/api';

export interface TreeNode extends ArchiveEntry {
  children: TreeNode[];
}

export function buildTree(entries: ArchiveEntry[]): TreeNode[] {
  const nodes = new Map<string, TreeNode>();
  const roots: TreeNode[] = [];

  for (const entry of entries) {
    const node: TreeNode = { ...entry, children: [] };
    nodes.set(entry.path, node);
    const cut = entry.path.lastIndexOf('/');
    const parent = cut > 0 ? nodes.get(entry.path.slice(0, cut)) : undefined;
    if (parent) parent.children.push(node);
    else roots.push(node);
  }
  return roots;
}

export function excludedRoots(excluded: Set<string>): string[] {
  const paths = [...excluded].sort();
  return paths.filter(
    (path) => !paths.some((other) => path.startsWith(`${other}/`)),
  );
}

export function selectedBytes(tree: TreeNode[], excluded: Set<string>): number {
  let total = 0;
  const walk = (nodes: TreeNode[], parentOut: boolean) => {
    for (const node of nodes) {
      const out = parentOut || excluded.has(node.path);
      const partial =
        !out && node.children.some((child) => hasExclusion(child, excluded));
      if (partial) walk(node.children, false);
      else if (!out) total += node.sizeBytes;
    }
  };
  walk(tree, false);
  return total;
}

function hasExclusion(node: TreeNode, excluded: Set<string>): boolean {
  if (excluded.has(node.path)) return true;
  return node.children.some((child) => hasExclusion(child, excluded));
}
