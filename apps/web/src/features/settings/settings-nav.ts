import type { Icon } from '@phosphor-icons/react';
import {
  HardDrivesIcon,
  InfoIcon,
  SlidersHorizontalIcon,
  UsersIcon,
} from '@phosphor-icons/react';
import type { ComponentType } from 'react';

import { AccountsSection } from '@/features/auth/accounts-section';
import { StorageBadge } from '@/features/storage/storage-badge';
import { StorageSection } from '@/features/storage/storage-section';
import { m } from '@/paraglide/messages.js';

import { AboutSection } from './about-section';
import { GeneralSection } from './general-section';
import type { SettingsSectionId } from './section-id';

export interface SettingsNavItem {
  id: SettingsSectionId;
  label: () => string;
  icon: Icon;
  content: ComponentType;
  badge?: ComponentType;
}

export const settingsNav: SettingsNavItem[] = [
  {
    id: 'general',
    label: m['app.settings.sections.general'],
    icon: SlidersHorizontalIcon,
    content: GeneralSection,
  },
  {
    id: 'accounts',
    label: m['app.settings.sections.accounts'],
    icon: UsersIcon,
    content: AccountsSection,
  },
  {
    id: 'storage',
    label: m['app.settings.sections.storage'],
    icon: HardDrivesIcon,
    content: StorageSection,
    badge: StorageBadge,
  },
  {
    id: 'about',
    label: m['app.settings.sections.about'],
    icon: InfoIcon,
    content: AboutSection,
  },
];
