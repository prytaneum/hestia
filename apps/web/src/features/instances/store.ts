import { createStore, useSelector } from '@tanstack/react-store';

import type { Instance } from '@/api/instance';

import type { InstanceSettingsSection } from './model/sections';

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
  section: InstanceSettingsSection;
}

export const settingsStore = createStore(
  { isOpen: false, instanceId: null, section: 'general' } as SettingsState,
  ({ setState }) => ({
    open: (instanceId: string, section: InstanceSettingsSection = 'general') =>
      setState(() => ({ isOpen: true, instanceId, section })),
    select: (section: InstanceSettingsSection) =>
      setState((state) => ({ ...state, section })),
    close: () => setState((state) => ({ ...state, isOpen: false })),
  }),
);

export function useSettingsDialog() {
  const state = useSelector(settingsStore, (current) => current);
  return { ...state, ...settingsStore.actions };
}
