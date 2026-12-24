import { ArrowsClockwiseIcon, TrashIcon } from '@phosphor-icons/react';
import { useState } from 'react';

import type { Instance } from '@/api/instance';
import { useAppForm } from '@/components/form/use-app-form';
import { useDirtyReport } from '@/components/form/use-dirty-report';
import { useSaveState } from '@/components/save/use-save-state';
import { SettingItem, SettingList } from '@/components/setting-item';
import { SettingsSection } from '@/components/settings-section';
import { Button } from '@/components/ui/button';
import { FieldGroup } from '@/components/ui/field';
import { IconPicker } from '@/features/icons';
import { m } from '@/paraglide/messages.js';

import { generalFormSchema, generalFormValues } from '../model/general-form';
import { instanceUpdate } from '../model/update';
import { useLoaderName } from '../queries/catalog';
import { useIconSource, useSetIcon } from '../queries/icons';
import { useUpdateInstance } from '../queries/instances';
import type { SettingsSectionProps } from '../registry';
import { useInstanceActions } from './instance-actions';
import { InstanceIcon } from './instance-icon';
import { ChangeVersionDialog } from './version-change-dialog';

export function GeneralSettings({
  instance,
  busy,
  onDirtyChange,
}: SettingsSectionProps) {
  return (
    <FieldGroup className="gap-8">
      <IdentitySettings
        instance={instance}
        busy={busy}
        onDirtyChange={onDirtyChange}
      />
      <DangerSettings instance={instance} />
    </FieldGroup>
  );
}

function IdentitySettings({
  instance,
  busy,
  onDirtyChange,
}: SettingsSectionProps) {
  const update = useUpdateInstance(instance.id);
  const setIcon = useSetIcon(instance.id);
  const image = useIconSource(instance);
  const loader = useLoaderName(instance.loader);
  const { state, run } = useSaveState();
  const [changing, setChanging] = useState(false);

  const form = useAppForm({
    defaultValues: generalFormValues(instance),
    validators: { onChange: generalFormSchema },
    listeners: {
      onChange: () => {
        if (update.isError) update.reset();
      },
    },
    onSubmit: ({ value, formApi }) =>
      run(async () => {
        const saved = await update.mutateAsync(
          instanceUpdate(instance, generalFormSchema.parse(value)),
        );
        formApi.reset(generalFormValues(saved));
      }),
  });
  useDirtyReport(form, onDirtyChange);

  return (
    <>
      <form
        onSubmit={(event) => {
          event.preventDefault();
          void form.handleSubmit();
        }}
      >
        <SettingsSection
          title={m['app.instances.settings.general']()}
          description={busy && m['app.instances.settings.stop_to_change']()}
        >
          <SettingList>
            <SettingItem label={m['app.instances.icon.label']()}>
              <IconPicker
                icon={instance.icon}
                image={image}
                subject={{
                  name: instance.name,
                  meta: `${loader} · ${instance.gameVersion}`,
                }}
                disabled={setIcon.isPending}
                onChange={(icon) => setIcon.mutate(icon)}
              >
                <InstanceIcon instance={instance} />
              </IconPicker>
            </SettingItem>
            <SettingItem
              htmlFor="instance-name"
              label={m['app.instances.settings.name']()}
            >
              <form.AppField name="name">
                {(field) => (
                  <field.TextField
                    id="instance-name"
                    className="w-64"
                    disabled={busy}
                  />
                )}
              </form.AppField>
            </SettingItem>
            <SettingItem
              label={
                <>
                  {m['app.instances.settings.version']()}
                  <span className="font-mono text-muted-foreground">
                    {loader} {instance.gameVersion}
                  </span>
                </>
              }
            >
              <Button
                type="button"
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
          <form.AppForm>
            <form.SaveActions
              state={state}
              error={update.error}
              disabled={busy}
            />
          </form.AppForm>
        </SettingsSection>
      </form>
      <ChangeVersionDialog
        instance={instance}
        open={changing}
        onOpenChange={setChanging}
      />
    </>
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
