import { createStore, useSelector } from '@tanstack/react-store';

import type { Instance, QuickPlay } from '@/api/instance';
import type { ById } from '@/lib/by-id';
import { createTargetDialog, useTargetDialog } from '@/lib/target-dialog';

export const removeStore = createTargetDialog<Instance>();

export const useRemoveDialog = () => useTargetDialog(removeStore);

export const duplicateStore = createTargetDialog<Instance>();

export const useDuplicateDialog = () => useTargetDialog(duplicateStore);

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

export const exportStore = createTargetDialog<Instance>();

export const useExportDialog = () => useTargetDialog(exportStore);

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
