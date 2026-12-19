import { MoonIcon, SunIcon } from '@phosphor-icons/react';

import { themes } from '@/features/theme';
import { m } from '@/paraglide/messages.js';

export function registerThemes() {
  themes.register(
    {
      id: 'light',
      order: 10,
      label: m['app.theme.light'],
      icon: SunIcon,
      mode: 'light',
    },
    {
      id: 'dark',
      order: 20,
      label: m['app.theme.dark'],
      icon: MoonIcon,
      mode: 'dark',
    },
  );
}
