import {
  ArrowsClockwiseIcon,
  CoffeeIcon,
  DesktopTowerIcon,
  HardDrivesIcon,
  InfoIcon,
  PackageIcon,
  PaintBrushIcon,
  PuzzlePieceIcon,
  SlidersHorizontalIcon,
  UsersIcon,
} from '@phosphor-icons/react';

import { AccountsSection } from '@/features/auth';
import { CurseForgeSection } from '@/features/content';
import { DaemonSection } from '@/features/daemon';
import { SyncSection } from '@/features/instances';
import { JavaSection } from '@/features/java';
import { LibrarySection } from '@/features/library';
import {
  AboutSection,
  GeneralSection,
  settingsSections,
} from '@/features/settings';
import { StorageBadge, StorageSection } from '@/features/storage';
import { AppearanceSection } from '@/features/theme';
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
      id: 'appearance',
      order: 20,
      label: m['app.settings.sections.appearance'],
      icon: PaintBrushIcon,
      content: AppearanceSection,
    },
    {
      id: 'library',
      order: 25,
      label: m['app.nav.library'],
      icon: PackageIcon,
      content: LibrarySection,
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
      id: 'content',
      order: 60,
      label: m['app.settings.sections.content'],
      icon: PuzzlePieceIcon,
      content: CurseForgeSection,
    },
    {
      id: 'sync',
      order: 70,
      label: m['app.settings.sections.sync'],
      icon: ArrowsClockwiseIcon,
      content: SyncSection,
    },
    {
      id: 'daemon',
      order: 80,
      label: m['app.settings.sections.daemon'],
      icon: DesktopTowerIcon,
      content: DaemonSection,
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
