import {
  CoffeeIcon,
  HardDrivesIcon,
  InfoIcon,
  SlidersHorizontalIcon,
  UsersIcon,
} from '@phosphor-icons/react';
import type { ComponentType } from 'react';

import {
  SidebarDialog,
  type SidebarDialogItem,
  sidebarItems,
} from '@/components/sidebar-dialog';
import { AccountsSection } from '@/features/auth';
import { JavaSection } from '@/features/java';
import { StorageBadge, StorageSection } from '@/features/storage';
import { m } from '@/paraglide/messages.js';

import { SETTINGS_SECTIONS, type SettingsSectionId } from '../model/sections';
import { useSettingsDialog } from '../store';
import { AboutSection } from './about-section';
import { GeneralSection } from './general-section';

export function SettingsDialog() {
  const { isOpen, section, open, close } = useSettingsDialog();

  return (
    <SidebarDialog
      open={isOpen}
      onClose={close}
      title={m['app.nav.settings']()}
      description={m['app.settings.description']()}
      root={m['app.nav.settings']()}
      items={settingsNav}
      active={section}
      onSelect={open}
    >
      {(item) => <item.content />}
    </SidebarDialog>
  );
}

type SettingsNavEntry = Omit<SidebarDialogItem<SettingsSectionId>, 'id'> & {
  content: ComponentType;
};

const settingsNav = sidebarItems<SettingsSectionId, SettingsNavEntry>(
  SETTINGS_SECTIONS,
  {
    general: {
      label: m['app.settings.sections.general'],
      icon: SlidersHorizontalIcon,
      content: GeneralSection,
    },
    accounts: {
      label: m['app.settings.sections.accounts'],
      icon: UsersIcon,
      content: AccountsSection,
    },
    storage: {
      label: m['app.settings.sections.storage'],
      icon: HardDrivesIcon,
      content: StorageSection,
      badge: StorageBadge,
    },
    java: {
      label: m['app.settings.sections.java'],
      icon: CoffeeIcon,
      content: JavaSection,
    },
    about: {
      label: m['app.settings.sections.about'],
      icon: InfoIcon,
      content: AboutSection,
    },
  },
);
