import { createStore, useSelector } from '@tanstack/react-store';

import { usePrefersDark } from '@/hooks/use-prefers-dark';
import { useRegistry } from '@/lib/registry';

import { DEFAULT_PREFERENCE, resolveTheme } from './model/preference';
import { themes } from './registry';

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

export function useActiveTheme() {
  const { preference } = useThemePreference();
  return resolveTheme(preference, usePrefersDark(), useRegistry(themes));
}
