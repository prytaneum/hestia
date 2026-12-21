import {
  ArrowsClockwiseIcon,
  CoffeeIcon,
  SlidersHorizontalIcon,
} from '@phosphor-icons/react';

import {
  ContentTab,
  useContentCount,
  useWorldCount,
  WorldsTab,
} from '@/features/content';
import {
  GeneralSettings,
  instanceSettingsSections,
  instanceTabs,
  JavaSettings,
  LogsTab,
  OverviewTab,
  SyncSettings,
} from '@/features/instances';
import { ServersTab, useServerCount } from '@/features/multiplayer';
import { ScreenshotsTab, useScreenshotCount } from '@/features/screenshots';
import { m } from '@/paraglide/messages.js';

export function registerInstance() {
  instanceTabs.register(
    {
      id: 'overview',
      order: 10,
      label: m['app.instances.tabs.overview'],
      content: OverviewTab,
    },
    {
      id: 'content',
      order: 20,
      label: m['app.instances.tabs.content'],
      content: ContentTab,
      useCount: useContentCount,
      fill: true,
    },
    {
      id: 'worlds',
      order: 30,
      label: m['app.instances.tabs.worlds'],
      content: WorldsTab,
      useCount: useWorldCount,
      fill: true,
    },
    {
      id: 'servers',
      order: 32,
      label: m['app.instances.tabs.servers'],
      content: ServersTab,
      useCount: useServerCount,
      fill: true,
    },
    {
      id: 'screenshots',
      order: 35,
      label: m['app.instances.tabs.screenshots'],
      content: ScreenshotsTab,
      useCount: useScreenshotCount,
      fill: true,
    },
    {
      id: 'logs',
      order: 40,
      label: m['app.instances.tabs.logs'],
      content: LogsTab,
      fill: true,
    },
  );
  instanceSettingsSections.register(
    {
      id: 'general',
      order: 10,
      label: m['app.instances.settings.general'],
      icon: SlidersHorizontalIcon,
      content: GeneralSettings,
    },
    {
      id: 'java',
      order: 20,
      label: m['app.instances.settings.java'],
      icon: CoffeeIcon,
      content: JavaSettings,
    },
    {
      id: 'sync',
      order: 30,
      label: m['app.instances.settings.sync'],
      icon: ArrowsClockwiseIcon,
      content: SyncSettings,
    },
  );
}
