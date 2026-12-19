import { useLayoutEffect } from 'react';

import { usePrefersDark } from '@/hooks/use-prefers-dark';
import { useRegistry } from '@/lib/registry';

import { resolveTheme } from '../model/preference';
import { themes } from '../registry';
import { useThemePreference } from '../store';

export function ThemeSync() {
  const { preference } = useThemePreference();
  const prefersDark = usePrefersDark();
  const theme = resolveTheme(preference, prefersDark, useRegistry(themes));

  useLayoutEffect(() => {
    if (!theme) return;
    const root = document.documentElement;
    root.dataset.theme = theme.id;
    root.classList.toggle('dark', theme.mode === 'dark');
    root.style.colorScheme = theme.mode;
  }, [theme]);

  return null;
}
