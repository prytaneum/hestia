import type { ComponentType } from 'react';

import type { SidebarDialogItem } from '@/components/sidebar-dialog';
import { type Contribution, createRegistry } from '@/lib/registry';

export interface SettingsSectionEntry
  extends SidebarDialogItem<string>,
    Contribution {
  content: ComponentType;
}

export const settingsSections = createRegistry<SettingsSectionEntry>();
