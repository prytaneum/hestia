import { createStore, useSelector } from '@tanstack/react-store';

import type { SettingsSectionId } from './model/sections';

interface SettingsState {
  isOpen: boolean;
  section: SettingsSectionId;
}

export const settingsStore = createStore(
  { isOpen: false, section: 'general' } as SettingsState,
  ({ setState }) => ({
    open: (section: SettingsSectionId = 'general') =>
      setState(() => ({ isOpen: true, section })),
    close: () => setState((state) => ({ ...state, isOpen: false })),
  }),
);

export function useSettingsDialog() {
  const state = useSelector(settingsStore, (current) => current);
  return { ...state, ...settingsStore.actions };
}
