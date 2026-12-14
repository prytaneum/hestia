import {
  CoffeeIcon,
  GearSixIcon,
  SlidersHorizontalIcon,
} from '@phosphor-icons/react';
import { type ComponentType, useState } from 'react';

import { ConfirmDialog } from '@/components/confirm-dialog';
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
  const [dirty, setDirty] = useState(false);
  const [pending, setPending] = useState<(() => void) | null>(null);

  if (!instance) return null;

  const guard = (action: () => void) => {
    if (dirty) setPending(() => action);
    else action();
  };

  return (
    <>
      <SidebarDialog
        open={open}
        onClose={() => guard(onClose)}
        title={m['app.instances.settings.title']({ name: instance.name })}
        description={m['app.instances.settings.description']()}
        root={instance.name}
        items={instanceSettingsNav}
        active={section}
        onSelect={(next) => {
          if (next !== section) guard(() => onSelect(next));
        }}
      >
        {(item) => (
          <item.content
            instance={instance}
            busy={busy}
            onDirtyChange={setDirty}
          />
        )}
      </SidebarDialog>
      <ConfirmDialog
        open={pending !== null}
        onOpenChange={(next) => {
          if (!next) setPending(null);
        }}
        title={m['app.instances.settings.unsaved_title']()}
        description={m['app.instances.settings.unsaved_description']()}
        confirmLabel={m['app.action.discard']()}
        onConfirm={() => {
          pending?.();
          setPending(null);
        }}
      />
    </>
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
