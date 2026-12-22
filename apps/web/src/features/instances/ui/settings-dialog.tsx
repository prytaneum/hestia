import { GearSixIcon } from '@phosphor-icons/react';

import { SettingsDialog } from '@/components/settings-dialog';
import { Button } from '@/components/ui/button';
import { useRegistry } from '@/lib/registry';
import { m } from '@/paraglide/messages.js';

import { isBusy } from '../model/status';
import { useInstance } from '../queries/instances';
import { useInstanceStatus } from '../queries/session';
import { instanceSettingsSections } from '../registry';
import { settingsStore, useSettingsDialog } from '../store';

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
  section: string;
  onSelect: (section: string) => void;
  onClose: () => void;
}) {
  const instance = useInstance(id).data;
  const busy = isBusy(useInstanceStatus(id));
  const sections = useRegistry(instanceSettingsSections);

  if (!instance) return null;

  return (
    <SettingsDialog
      open={open}
      onClose={onClose}
      title={m['app.instances.settings.title']({ name: instance.name })}
      description={m['app.instances.settings.description']()}
      root={instance.name}
      items={sections}
      active={section}
      onSelect={onSelect}
    >
      {(item, onDirtyChange) => (
        <item.content
          instance={instance}
          busy={busy}
          onDirtyChange={onDirtyChange}
        />
      )}
    </SettingsDialog>
  );
}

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
