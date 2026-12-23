import { createStore, useSelector } from '@tanstack/react-store';

import type {
  FileEntry,
  Server,
  ServerRef,
  ServerWorld,
  Task,
} from '@/api/server';

import type { BackupTarget } from './model/backups';

interface RemoveState {
  isOpen: boolean;
  target: Server | null;
}

export const removeStore = createStore(
  { isOpen: false, target: null } as RemoveState,
  ({ setState }) => ({
    open: (target: Server) => setState(() => ({ isOpen: true, target })),
    close: () => setState((state) => ({ ...state, isOpen: false })),
  }),
);

export function useRemoveDialog() {
  const state = useSelector(removeStore, (current) => current);
  return { ...state, ...removeStore.actions };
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

type FileDialog = 'edit' | 'rename' | 'remove';

interface FileState {
  dialog: FileDialog | null;
  folder: string;
  file: FileEntry | null;
}

export const fileStore = createStore(
  { dialog: null, folder: '', file: null } as FileState,
  ({ setState }) => ({
    open: (dialog: FileDialog, folder: string, file: FileEntry) =>
      setState(() => ({ dialog, folder, file })),
    close: () => setState((state) => ({ ...state, dialog: null })),
  }),
);

export function useFileDialog() {
  const state = useSelector(fileStore, (current) => current);
  return { ...state, ...fileStore.actions };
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
