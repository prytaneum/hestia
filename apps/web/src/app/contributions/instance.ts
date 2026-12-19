import { CoffeeIcon, SlidersHorizontalIcon } from '@phosphor-icons/react';

import {
  GeneralSettings,
  instanceSettingsSections,
  instanceTabs,
  JavaSettings,
  LogsTab,
  OverviewTab,
} from '@/features/instances';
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
  );
}
