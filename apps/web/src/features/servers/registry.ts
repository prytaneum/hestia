import type { Icon } from '@phosphor-icons/react';
import type { ComponentType } from 'react';

import type { Remote } from '@/api/daemon';
import type { Server } from '@/api/server';
import type { SidebarDialogItem } from '@/components/sidebar-dialog';
import { type Contribution, createRegistry } from '@/lib/registry';

export interface ServerTabProps {
  server: Server;
  remote: Remote;
}

export interface ServerTabEntry extends Contribution {
  label: () => string;
  content: ComponentType<ServerTabProps>;
  useCount?: (server: Server) => number | undefined;
  fill?: boolean;
}

export const serverTabs = createRegistry<ServerTabEntry>();

export interface ServerSettingsProps {
  server: Server;
  onDirtyChange: (dirty: boolean) => void;
}

export interface ServerSettingsEntry
  extends SidebarDialogItem<string>,
    Contribution {
  content: ComponentType<ServerSettingsProps>;
}

export const serverSettingsSections = createRegistry<ServerSettingsEntry>();

export interface SoftwareVisual extends Contribution {
  background: string;
  symbol?: string;
  icon?: Icon;
  summary: () => string;
}

export const softwareVisuals = createRegistry<SoftwareVisual>();
