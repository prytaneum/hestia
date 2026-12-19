import { createStore, useSelector } from '@tanstack/react-store';

import { DEFAULT_PREFERENCE } from './model/preference';

const STORAGE_KEY = 'hestia.theme';

function readPreference(): string {
  try {
    return localStorage.getItem(STORAGE_KEY) ?? DEFAULT_PREFERENCE;
  } catch {
    return DEFAULT_PREFERENCE;
  }
}

export const themeStore = createStore(
  { preference: readPreference() },
  ({ setState }) => ({
    choose: (preference: string) => {
      try {
        localStorage.setItem(STORAGE_KEY, preference);
      } catch {}
      setState(() => ({ preference }));
    },
  }),
);

export function useThemePreference() {
  const { preference } = useSelector(themeStore, (current) => current);
  return { preference, choose: themeStore.actions.choose };
}
