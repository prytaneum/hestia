import {
  CoffeeIcon,
  HardDrivesIcon,
  InfoIcon,
  SlidersHorizontalIcon,
  UsersIcon,
} from '@phosphor-icons/react';

import { AccountsSection } from '@/features/auth';
import { JavaSection } from '@/features/java';
import {
  AboutSection,
  GeneralSection,
  settingsSections,
} from '@/features/settings';
import { StorageBadge, StorageSection } from '@/features/storage';
import { m } from '@/paraglide/messages.js';

export function registerSettings() {
  settingsSections.register(
    {
      id: 'general',
      order: 10,
      label: m['app.settings.sections.general'],
      icon: SlidersHorizontalIcon,
      content: GeneralSection,
    },
    {
      id: 'accounts',
      order: 30,
      label: m['app.settings.sections.accounts'],
      icon: UsersIcon,
      content: AccountsSection,
    },
    {
      id: 'storage',
      order: 40,
      label: m['app.settings.sections.storage'],
      icon: HardDrivesIcon,
      content: StorageSection,
      badge: StorageBadge,
    },
    {
      id: 'java',
      order: 50,
      label: m['app.settings.sections.java'],
      icon: CoffeeIcon,
      content: JavaSection,
    },
    {
      id: 'about',
      order: 100,
      label: m['app.settings.sections.about'],
      icon: InfoIcon,
      content: AboutSection,
    },
  );
}
