import { createStore, useSelector } from '@tanstack/react-store';

import type { Instance, QuickPlay } from '@/api/instance';
import type { ById } from '@/lib/by-id';

interface InstanceDialogState {
  isOpen: boolean;
  target: Instance | null;
}

export const removeStore = createStore(
  { isOpen: false, target: null } as InstanceDialogState,
  ({ setState }) => ({
    open: (target: Instance) => setState(() => ({ isOpen: true, target })),
    close: () => setState((state) => ({ ...state, isOpen: false })),
  }),
);

export function useRemoveDialog() {
  const state = useSelector(removeStore, (current) => current);
  return { ...state, ...removeStore.actions };
}

export const duplicateStore = createStore(
  { isOpen: false, target: null } as InstanceDialogState,
  ({ setState }) => ({
    open: (target: Instance) => setState(() => ({ isOpen: true, target })),
    close: () => setState((state) => ({ ...state, isOpen: false })),
  }),
);

export function useDuplicateDialog() {
  const state = useSelector(duplicateStore, (current) => current);
  return { ...state, ...duplicateStore.actions };
}

interface SettingsState {
  isOpen: boolean;
  instanceId: string | null;
  section: string;
}

export const settingsStore = createStore(
  { isOpen: false, instanceId: null, section: 'general' } as SettingsState,
  ({ setState }) => ({
    open: (instanceId: string, section = 'general') =>
      setState(() => ({ isOpen: true, instanceId, section })),
    select: (section: string) => setState((state) => ({ ...state, section })),
    close: () => setState((state) => ({ ...state, isOpen: false })),
  }),
);

export function useSettingsDialog() {
  const state = useSelector(settingsStore, (current) => current);
  return { ...state, ...settingsStore.actions };
}

interface ExportState {
  isOpen: boolean;
  target: Instance | null;
}

export const exportStore = createStore(
  { isOpen: false, target: null } as ExportState,
  ({ setState }) => ({
    open: (target: Instance) => setState(() => ({ isOpen: true, target })),
    close: () => setState((state) => ({ ...state, isOpen: false })),
  }),
);

export function useExportDialog() {
  const state = useSelector(exportStore, (current) => current);
  return { ...state, ...exportStore.actions };
}

export const targetStore = createStore(
  {} as ById<QuickPlay | undefined>,
  ({ setState }) => ({
    remember: (id: string, target: QuickPlay | undefined) =>
      setState((targets) => ({ ...targets, [id]: target })),
  }),
);

export function useLastTarget(id: string): QuickPlay | undefined {
  return useSelector(targetStore, (targets) => targets[id]);
}
