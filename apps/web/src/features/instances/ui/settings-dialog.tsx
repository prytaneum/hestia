import { GearSixIcon } from '@phosphor-icons/react';
import { useState } from 'react';

import { ConfirmDialog } from '@/components/confirm-dialog';
import { SidebarDialog } from '@/components/sidebar-dialog';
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
        items={sections}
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
