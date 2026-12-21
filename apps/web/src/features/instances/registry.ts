import type { ComponentType } from 'react';

import type {
  Instance,
  InstanceStatus,
  QuickPlay,
  QuickPlaySupport,
} from '@/api/instance';
import type { SidebarDialogItem } from '@/components/sidebar-dialog';
import { type Contribution, createRegistry } from '@/lib/registry';

export interface InstanceTabProps {
  instance: Instance;
  status: InstanceStatus | undefined;
  busy: boolean;
  support: QuickPlaySupport | undefined;
  play: (target: QuickPlay) => void;
}

export interface InstanceTabEntry extends Contribution {
  label: () => string;
  content: ComponentType<InstanceTabProps>;
  useCount?: (instanceId: string) => number | undefined;
  fill?: boolean;
}

export const instanceTabs = createRegistry<InstanceTabEntry>();

export interface SettingsSectionProps {
  instance: Instance;
  busy: boolean;
  onDirtyChange: (dirty: boolean) => void;
}

export interface InstanceSettingsEntry
  extends SidebarDialogItem<string>,
    Contribution {
  content: ComponentType<SettingsSectionProps>;
}

export const instanceSettingsSections = createRegistry<InstanceSettingsEntry>();
