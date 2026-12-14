import {
  CoffeeIcon,
  GearSixIcon,
  SlidersHorizontalIcon,
} from '@phosphor-icons/react';
import type { ComponentType } from 'react';

import {
  SidebarDialog,
  type SidebarDialogItem,
  sidebarItems,
} from '@/components/sidebar-dialog';
import { Button } from '@/components/ui/button';
import { m } from '@/paraglide/messages.js';

import {
  INSTANCE_SETTINGS_SECTIONS,
  type InstanceSettingsSection,
  type SettingsSectionProps,
} from '../model/sections';
import { isBusy } from '../model/status';
import { useInstance } from '../queries/instances';
import { useInstanceStatus } from '../queries/session';
import { settingsStore, useSettingsDialog } from '../store';
import { GeneralSettings } from './general-settings';
import { JavaSettings } from './java-settings';

export function InstanceSettingsDialog() {
  const { isOpen, instanceId, section, select, close } = useSettingsDialog();
  if (!instanceId) return null;

  return (
    <InstanceSettings
      id={instanceId}
      open={isOpen}
      section={section}
      onSelect={select}
      onClose={close}
    />
  );
}

function InstanceSettings({
  id,
  open,
  section,
  onSelect,
  onClose,
}: {
  id: string;
  open: boolean;
  section: InstanceSettingsSection;
  onSelect: (section: InstanceSettingsSection) => void;
  onClose: () => void;
}) {
  const instance = useInstance(id).data;
  const busy = isBusy(useInstanceStatus(id));

  if (!instance) return null;

  return (
    <SidebarDialog
      open={open}
      onClose={onClose}
      title={m['app.instances.settings.title']({ name: instance.name })}
      description={m['app.instances.settings.description']()}
      root={instance.name}
      items={instanceSettingsNav}
      active={section}
      onSelect={onSelect}
    >
      {(item) => <item.content instance={instance} busy={busy} />}
    </SidebarDialog>
  );
}

type InstanceSettingsNavEntry = Omit<
  SidebarDialogItem<InstanceSettingsSection>,
  'id'
> & {
  content: ComponentType<SettingsSectionProps>;
};

const instanceSettingsNav = sidebarItems<
  InstanceSettingsSection,
  InstanceSettingsNavEntry
>(INSTANCE_SETTINGS_SECTIONS, {
  general: {
    label: m['app.instances.settings.general'],
    icon: SlidersHorizontalIcon,
    content: GeneralSettings,
  },
  java: {
    label: m['app.instances.settings.java'],
    icon: CoffeeIcon,
    content: JavaSettings,
  },
});

export function SettingsButton({ instanceId }: { instanceId: string }) {
  const label = m['app.instances.action.settings']();

  return (
    <Button
      variant="outline"
      size="icon"
      aria-label={label}
      title={label}
      onClick={() => settingsStore.actions.open(instanceId)}
    >
      <GearSixIcon />
    </Button>
  );
}
