import type { ComponentType } from 'react';

import type { Skin } from '@/api/skins';
import { type Contribution, createRegistry } from '@/lib/registry';

export interface SkinTabEntry extends Contribution {
  label: () => string;
  menu?: ComponentType<{ skin: Skin }>;
}

export const skinTabs = createRegistry<SkinTabEntry>();
