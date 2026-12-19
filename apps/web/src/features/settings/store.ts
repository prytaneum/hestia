import { createStore, useSelector } from '@tanstack/react-store';

interface SettingsState {
  isOpen: boolean;
  section: string;
}

export const settingsStore = createStore(
  { isOpen: false, section: 'general' } as SettingsState,
  ({ setState }) => ({
    open: (section = 'general') => setState(() => ({ isOpen: true, section })),
    close: () => setState((state) => ({ ...state, isOpen: false })),
  }),
);

export function useSettingsDialog() {
  const state = useSelector(settingsStore, (current) => current);
  return { ...state, ...settingsStore.actions };
}
