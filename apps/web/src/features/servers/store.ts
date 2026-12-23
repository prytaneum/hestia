import { createStore, useSelector } from '@tanstack/react-store';

import type {
  FileEntry,
  Server,
  ServerRef,
  ServerWorld,
} from '@/api/server';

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
