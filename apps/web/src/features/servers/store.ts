import { createStore, useSelector } from '@tanstack/react-store';

import type { Player, Server, ServerRef, Task } from '@/api/server';
import { createTargetDialog, useTargetDialog } from '@/lib/target-dialog';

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
import type { PackChoice } from './model/pack';
import { serverKey } from './model/server-key';

export const removeStore = createTargetDialog<Server>();

export const useRemoveDialog = () => useTargetDialog(removeStore);

export const duplicateStore = createTargetDialog<Server>();

export const useDuplicateDialog = () => useTargetDialog(duplicateStore);

export const playStore = createTargetDialog<Server>();

export const usePlayDialog = () => useTargetDialog(playStore);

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

interface PackState {
  isOpen: boolean;
  target: ServerRef | null;
  pack: PackChoice | null;
}

export const packStore = createStore(
  { isOpen: false, target: null, pack: null } as PackState,
  ({ setState }) => ({
    open: ({ remote, id }: ServerRef, pack: PackChoice) =>
      setState(() => ({ isOpen: true, target: { remote, id }, pack })),
    close: () => setState((state) => ({ ...state, isOpen: false })),
  }),
);

export function usePackDialog() {
  const state = useSelector(packStore, (current) => current);
  return { ...state, ...packStore.actions };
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

interface LogState {
  selected: Readonly<Record<string, string | null>>;
}

export const logStore = createStore(
  { selected: {} } as LogState,
  ({ setState }) => ({
    select: (server: ServerRef, path: string | null) =>
      setState(({ selected }) => ({
        selected: { ...selected, [serverKey(server)]: path },
      })),
  }),
);

export function useSelectedLog(server: ServerRef) {
  const key = serverKey(server);
  return useSelector(logStore, ({ selected }) => selected[key] ?? null);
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
  server: ServerRef | null;
  task: Task | null;
}

export const taskStore = createStore(
  { dialog: null, server: null, task: null } as TaskState,
  ({ setState }) => ({
    open: (dialog: TaskDialog, server: ServerRef, task: Task | null) =>
      setState(() => ({ dialog, server, task })),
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
