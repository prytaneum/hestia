import type { EditorState, Text } from '@codemirror/state';

import { type FileMove, isWithin, parentPath, rebase } from './files';

export interface OpenFile {
  path: string;
  size: number;
}

export interface UploadStatus {
  name: string;
  done: number;
  total: number;
  stopping: boolean;
}

export interface Workspace {
  expanded: string[];
  open: OpenFile[];
  active: string | null;
  revealed: string | null;
  upload: UploadStatus | null;
}

export interface Draft {
  state: EditorState;
  saved: Text;
  crlf: boolean;
}

export type Drafts = Readonly<Record<string, Draft>>;

export const EMPTY_WORKSPACE: Workspace = {
  expanded: [],
  open: [],
  active: null,
  revealed: null,
  upload: null,
};

export const NO_DRAFTS: Drafts = {};

export function toggleFolder(workspace: Workspace, path: string): Workspace {
  const { expanded } = workspace;
  return {
    ...workspace,
    expanded: expanded.includes(path)
      ? expanded.filter((folder) => folder !== path)
      : [...expanded, path],
  };
}

export function expandTo(workspace: Workspace, folder: string): Workspace {
  const expanded = new Set(workspace.expanded);
  for (let path = folder; path !== ''; path = parentPath(path)) {
    expanded.add(path);
  }
  return expanded.size === workspace.expanded.length
    ? workspace
    : { ...workspace, expanded: [...expanded] };
}

export function reveal(workspace: Workspace, path: string): Workspace {
  return { ...expandTo(workspace, parentPath(path)), revealed: path };
}

export function openFile(workspace: Workspace, file: OpenFile): Workspace {
  const known = workspace.open.some(({ path }) => path === file.path);
  return {
    ...workspace,
    open: known ? workspace.open : [...workspace.open, file],
    active: file.path,
    revealed: null,
  };
}

function keepOpen(workspace: Workspace, open: OpenFile[]): Workspace {
  const { active } = workspace;
  if (open.some(({ path }) => path === active)) return { ...workspace, open };
  const index = workspace.open.findIndex(({ path }) => path === active);
  const next = open[Math.min(Math.max(index, 0), open.length - 1)];
  return { ...workspace, open, active: next?.path ?? null };
}

export function closeFile(workspace: Workspace, path: string): Workspace {
  return keepOpen(
    workspace,
    workspace.open.filter((file) => file.path !== path),
  );
}

export function forgetFile(workspace: Workspace, path: string): Workspace {
  return keepOpen(
    {
      ...workspace,
      expanded: workspace.expanded.filter((folder) => !isWithin(folder, path)),
    },
    workspace.open.filter((file) => !isWithin(file.path, path)),
  );
}

export function moveFile(workspace: Workspace, move: FileMove): Workspace {
  const { active, expanded, open } = workspace;
  return {
    ...workspace,
    expanded: expanded.map((path) => rebase(path, move)),
    open: open.map((file) => ({ ...file, path: rebase(file.path, move) })),
    active: active === null ? null : rebase(active, move),
  };
}

export function mapDrafts(
  drafts: Drafts,
  rename: (path: string) => string | null,
): Drafts {
  return Object.fromEntries(
    Object.entries(drafts).flatMap(([path, draft]) => {
      const next = rename(path);
      return next === null ? [] : [[next, draft]];
    }),
  );
}
