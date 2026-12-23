import { createStore, useSelector } from '@tanstack/react-store';

import type {
  Player,
  Server,
  ServerRef,
  ServerWorld,
  Task,
} from '@/api/server';

import type { BackupTarget } from './model/backups';
import type { FileNode, FileSort, FileSortKey } from './model/file-tree';
import {
  closeFile,
  type Draft,
  type Drafts,
  EMPTY_WORKSPACE,
  forgetFile,
  mapDrafts,
  moveFile,
  NO_DRAFTS,
  type Workspace,
} from './model/file-workspace';
import { type FileMove, isWithin, rebase } from './model/files';
import { serverKey } from './model/server-key';

interface ServerDialogState {
  isOpen: boolean;
  target: Server | null;
}

export const removeStore = createStore(
  { isOpen: false, target: null } as ServerDialogState,
  ({ setState }) => ({
    open: (target: Server) => setState(() => ({ isOpen: true, target })),
    close: () => setState((state) => ({ ...state, isOpen: false })),
  }),
);

export function useRemoveDialog() {
  const state = useSelector(removeStore, (current) => current);
  return { ...state, ...removeStore.actions };
}

export const duplicateStore = createStore(
  { isOpen: false, target: null } as ServerDialogState,
  ({ setState }) => ({
    open: (target: Server) => setState(() => ({ isOpen: true, target })),
    close: () => setState((state) => ({ ...state, isOpen: false })),
  }),
);

export function useDuplicateDialog() {
  const state = useSelector(duplicateStore, (current) => current);
  return { ...state, ...duplicateStore.actions };
}

interface SettingsState {
  isOpen: boolean;
  target: ServerRef | null;
  section: string;
}

export const settingsStore = createStore(
  { isOpen: false, target: null, section: 'general' } as SettingsState,
  ({ setState }) => ({
    open: ({ remote, id }: ServerRef, section = 'general') =>
      setState(() => ({ isOpen: true, target: { remote, id }, section })),
    select: (section: string) => setState((state) => ({ ...state, section })),
    close: () => setState((state) => ({ ...state, isOpen: false })),
  }),
);

export function useSettingsDialog() {
  const state = useSelector(settingsStore, (current) => current);
  return { ...state, ...settingsStore.actions };
}

interface ChangeState {
  isOpen: boolean;
  target: ServerRef | null;
  softwareVersion: string | null;
}

export const changeStore = createStore(
  { isOpen: false, target: null, softwareVersion: null } as ChangeState,
  ({ setState }) => ({
    open: ({ remote, id }: ServerRef, softwareVersion: string | null = null) =>
      setState(() => ({
        isOpen: true,
        target: { remote, id },
        softwareVersion,
      })),
    close: () => setState((state) => ({ ...state, isOpen: false })),
  }),
);

export function useChangeDialog() {
  const state = useSelector(changeStore, (current) => current);
  return { ...state, ...changeStore.actions };
}

interface RemoveWorldState {
  isOpen: boolean;
  target: ServerWorld | null;
}

export const removeWorldStore = createStore(
  { isOpen: false, target: null } as RemoveWorldState,
  ({ setState }) => ({
    open: (target: ServerWorld) => setState(() => ({ isOpen: true, target })),
    close: () => setState((state) => ({ ...state, isOpen: false })),
  }),
);

export function useRemoveWorldDialog() {
  const state = useSelector(removeWorldStore, (current) => current);
  return { ...state, ...removeWorldStore.actions };
}

type FileDialog = 'new-file' | 'new-folder' | 'rename' | 'remove';

interface FileState {
  dialog: FileDialog | null;
  folder: string;
  targets: FileNode[];
}

export const fileStore = createStore(
  { dialog: null, folder: '', targets: [] } as FileState,
  ({ setState }) => ({
    create: (dialog: 'new-file' | 'new-folder', folder: string) =>
      setState(() => ({ dialog, folder, targets: [] })),
    open: (dialog: 'rename' | 'remove', targets: FileNode[]) =>
      setState((state) => ({ ...state, dialog, targets })),
    close: () => setState((state) => ({ ...state, dialog: null })),
  }),
);

export function useFileDialog() {
  const state = useSelector(fileStore, (current) => current);
  return { ...state, ...fileStore.actions };
}

interface FileClipboard {
  server: string;
  paths: string[];
}

interface WorkspaceState {
  workspaces: Readonly<Record<string, Workspace>>;
  drafts: Readonly<Record<string, Drafts>>;
  clipboard: FileClipboard | null;
  sort: FileSort;
  sidebar: { width: number; hidden: boolean };
}

export const workspaceStore = createStore(
  {
    workspaces: {},
    drafts: {},
    clipboard: null,
    sort: { key: 'name', descending: false },
    sidebar: { width: 240, hidden: false },
  } as WorkspaceState,
  ({ setState }) => {
    const change = (
      server: ServerRef,
      update: (workspace: Workspace) => Workspace,
    ) =>
      setState((state) => {
        const key = serverKey(server);
        const workspace = state.workspaces[key] ?? EMPTY_WORKSPACE;
        return {
          ...state,
          workspaces: { ...state.workspaces, [key]: update(workspace) },
        };
      });
    const renameDrafts = (
      server: ServerRef,
      rename: (path: string) => string | null,
    ) =>
      setState((state) => {
        const key = serverKey(server);
        const drafts = mapDrafts(state.drafts[key] ?? NO_DRAFTS, rename);
        return { ...state, drafts: { ...state.drafts, [key]: drafts } };
      });

    return {
      change,
      close: (server: ServerRef, path: string) => {
        change(server, (workspace) => closeFile(workspace, path));
        renameDrafts(server, (draft) => (draft === path ? null : draft));
      },
      forget: (server: ServerRef, path: string) => {
        change(server, (workspace) => forgetFile(workspace, path));
        renameDrafts(server, (draft) => (isWithin(draft, path) ? null : draft));
      },
      move: (server: ServerRef, move: FileMove) => {
        renameDrafts(server, (draft) => rebase(draft, move));
        change(server, (workspace) => moveFile(workspace, move));
      },
      setDraft: (server: ServerRef, path: string, draft: Draft | null) => {
        if (!draft) {
          renameDrafts(server, (other) => (other === path ? null : other));
          return;
        }
        setState((state) => {
          const key = serverKey(server);
          const drafts = { ...state.drafts[key], [path]: draft };
          return { ...state, drafts: { ...state.drafts, [key]: drafts } };
        });
      },
      cut: (server: ServerRef, paths: string[]) =>
        setState((state) => ({
          ...state,
          clipboard: { server: serverKey(server), paths },
        })),
      clearClipboard: () =>
        setState((state) => ({ ...state, clipboard: null })),
      sortBy: (key: FileSortKey) =>
        setState((state) => ({
          ...state,
          sort: {
            key,
            descending: state.sort.key === key && !state.sort.descending,
          },
        })),
      setSidebar: (sidebar: Partial<WorkspaceState['sidebar']>) =>
        setState((state) => ({
          ...state,
          sidebar: { ...state.sidebar, ...sidebar },
        })),
    };
  },
);

export function useWorkspace(server: ServerRef) {
  const key = serverKey(server);
  return useSelector(
    workspaceStore,
    ({ workspaces }) => workspaces[key] ?? EMPTY_WORKSPACE,
  );
}

export function useDrafts(server: ServerRef) {
  const key = serverKey(server);
  return useSelector(workspaceStore, ({ drafts }) => drafts[key] ?? NO_DRAFTS);
}

export function useCutPaths(server: ServerRef) {
  const key = serverKey(server);
  return useSelector(workspaceStore, ({ clipboard }) =>
    clipboard?.server === key ? clipboard.paths : null,
  );
}

type BackupDialog = 'restore' | 'create' | 'remove';

interface BackupState {
  dialog: BackupDialog | null;
  target: BackupTarget | null;
}

export const backupStore = createStore(
  { dialog: null, target: null } as BackupState,
  ({ setState }) => ({
    open: (dialog: BackupDialog, target: BackupTarget) =>
      setState(() => ({ dialog, target })),
    close: () => setState((state) => ({ ...state, dialog: null })),
  }),
);

export function useBackupDialog() {
  const state = useSelector(backupStore, (current) => current);
  return { ...state, ...backupStore.actions };
}

type TaskDialog = 'edit' | 'remove';

interface TaskState {
  dialog: TaskDialog | null;
  task: Task | null;
}

export const taskStore = createStore(
  { dialog: null, task: null } as TaskState,
  ({ setState }) => ({
    open: (dialog: TaskDialog, task: Task | null) =>
      setState(() => ({ dialog, task })),
    close: () => setState((state) => ({ ...state, dialog: null })),
  }),
);

export function useTaskDialog() {
  const state = useSelector(taskStore, (current) => current);
  return { ...state, ...taskStore.actions };
}

type PlayerDialog = 'add' | 'kick' | 'ban' | 'op' | 'whitelist';

interface PlayerState {
  dialog: PlayerDialog | null;
  player: Player | null;
  name: string;
}

export const playerStore = createStore(
  { dialog: null, player: null, name: '' } as PlayerState,
  ({ setState }) => ({
    open: (dialog: 'kick' | 'ban' | 'op', player: Player) =>
      setState((state) => ({ ...state, dialog, player })),
    add: (name = '') =>
      setState((state) => ({ ...state, dialog: 'add', name })),
    turnOnWhitelist: () =>
      setState((state) => ({ ...state, dialog: 'whitelist' })),
    close: () => setState((state) => ({ ...state, dialog: null })),
  }),
);

export function usePlayerDialog() {
  const state = useSelector(playerStore, (current) => current);
  return { ...state, ...playerStore.actions };
}
