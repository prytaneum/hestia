import { ArrowsClockwiseIcon, TrashIcon } from '@phosphor-icons/react';
import { useState } from 'react';

import type { Instance } from '@/api/instance';
import { SavedInput } from '@/components/save/saved-input';
import { SettingItem, SettingList } from '@/components/setting-item';
import { SettingsSection } from '@/components/settings-section';
import { Button } from '@/components/ui/button';
import { FieldGroup } from '@/components/ui/field';
import { m } from '@/paraglide/messages.js';

import { loaderLabel } from '../model/loader';
import type { SettingsSectionProps } from '../model/sections';
import { instanceUpdate } from '../model/update';
import { useUpdateInstance } from '../queries/instances';
import { ChangeVersionDialog } from './change-version-dialog';
import { useInstanceActions } from './instance-actions';

export function GeneralSettings({ instance, busy }: SettingsSectionProps) {
  return (
    <FieldGroup className="gap-8">
      <IdentitySettings instance={instance} busy={busy} />
      <DangerSettings instance={instance} />
    </FieldGroup>
  );
}

function IdentitySettings({
  instance,
  busy,
}: {
  instance: Instance;
  busy: boolean;
}) {
  const update = useUpdateInstance(instance.id);
  const [changing, setChanging] = useState(false);

  return (
    <SettingsSection
      title={m['app.instances.settings.general']()}
      description={busy && m['app.instances.settings.stop_to_change']()}
    >
      <SettingList>
        <SettingItem
          htmlFor="instance-name"
          label={m['app.instances.settings.name']()}
        >
          <SavedInput
            id="instance-name"
            trailing
            value={instance.name}
            disabled={busy}
            validate={(name) =>
              name ? null : m['app.instances.settings.name_required']()
            }
            onSave={(name) =>
              update.mutateAsync(instanceUpdate(instance, { name }))
            }
          />
        </SettingItem>
        <SettingItem
          label={
            <>
              {m['app.instances.settings.version']()}
              <span className="font-mono text-muted-foreground">
                {loaderLabel[instance.loader]()} {instance.gameVersion}
              </span>
            </>
          }
        >
          <Button
            variant="outline"
            size="sm"
            disabled={busy}
            onClick={() => setChanging(true)}
          >
            <ArrowsClockwiseIcon data-icon="inline-start" />
            {m['app.instances.settings.change_version']()}
          </Button>
        </SettingItem>
      </SettingList>
      <ChangeVersionDialog
        instance={instance}
        open={changing}
        onOpenChange={setChanging}
      />
    </SettingsSection>
  );
}

function DangerSettings({ instance }: { instance: Instance }) {
  const { remove } = useInstanceActions(instance);

  return (
    <SettingsSection title={m['app.instances.settings.danger']()}>
      <SettingList>
        <SettingItem
          label={m['app.instances.settings.remove']()}
          description={m['app.instances.settings.remove_hint']()}
        >
          <Button
            variant="destructive"
            size="sm"
            disabled={remove.disabled}
            onClick={remove.onSelect}
          >
            <TrashIcon data-icon="inline-start" />
            {remove.label}
          </Button>
        </SettingItem>
      </SettingList>
    </SettingsSection>
  );
}
