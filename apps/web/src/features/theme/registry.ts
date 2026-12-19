import type { Icon } from '@phosphor-icons/react';

import { type Contribution, createRegistry } from '@/lib/registry';

export type ThemeMode = 'light' | 'dark';

export interface ThemeEntry extends Contribution {
  label: () => string;
  icon: Icon;
  mode: ThemeMode;
}

export const themes = createRegistry<ThemeEntry>();
