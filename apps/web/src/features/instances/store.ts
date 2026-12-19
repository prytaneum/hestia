import { createStore, useSelector } from '@tanstack/react-store';

import type { Instance } from '@/api/instance';

interface RemoveState {
  isOpen: boolean;
  target: Instance | null;
}

export const removeStore = createStore(
  { isOpen: false, target: null } as RemoveState,
  ({ setState }) => ({
    open: (target: Instance) => setState(() => ({ isOpen: true, target })),
    close: () => setState((state) => ({ ...state, isOpen: false })),
  }),
);

export function useRemoveDialog() {
  const state = useSelector(removeStore, (current) => current);
  return { ...state, ...removeStore.actions };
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
