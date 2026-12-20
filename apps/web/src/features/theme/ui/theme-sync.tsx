import { useLayoutEffect } from 'react';

import { useActiveTheme } from '../store';

export function ThemeSync() {
  const theme = useActiveTheme();

  useLayoutEffect(() => {
    if (!theme) return;
    const root = document.documentElement;
    root.dataset.theme = theme.id;
    root.classList.toggle('dark', theme.mode === 'dark');
    root.style.colorScheme = theme.mode;
  }, [theme]);

  return null;
}
