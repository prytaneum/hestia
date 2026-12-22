import { ArrowsClockwiseIcon, TrashIcon } from '@phosphor-icons/react';
import { useState } from 'react';

import type { Server } from '@/api/server';
import { useAppForm } from '@/components/form/use-app-form';
import { useDirtyReport } from '@/components/form/use-dirty-report';
import { useSaveState } from '@/components/save/use-save-state';
import { SettingItem, SettingList } from '@/components/setting-item';
import { SettingsSection } from '@/components/settings-section';
import { Button } from '@/components/ui/button';
import { FieldGroup } from '@/components/ui/field';
import { m } from '@/paraglide/messages.js';

import { generalFormSchema, generalFormValues } from '../model/settings-forms';
import { isBusy } from '../model/status';
import { useUpdateServer } from '../queries/servers';
import { useServerSoftware } from '../queries/software';
import type { ServerSettingsProps } from '../registry';
import { removeStore } from '../store';
import { ChangeVersionDialog } from './version-change-dialog';

export function ServerGeneralSettings(props: ServerSettingsProps) {
  return (
    <FieldGroup className="gap-8">
      <IdentitySettings {...props} />
      <DangerSettings server={props.server} />
    </FieldGroup>
  );
}

function IdentitySettings({ server, onDirtyChange }: ServerSettingsProps) {
  const update = useUpdateServer(server);
  const software = useServerSoftware(server);
  const { state, run } = useSaveState();
  const [changing, setChanging] = useState(false);

  const form = useAppForm({
    defaultValues: generalFormValues(server),
    validators: { onChange: generalFormSchema },
    listeners: {
      onChange: () => {
        if (update.isError) update.reset();
      },
    },
    onSubmit: ({ value, formApi }) =>
      run(async () => {
        const saved = await update.mutateAsync(generalFormSchema.parse(value));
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
        <SettingsSection title={m['app.servers.settings.general']()}>
          <SettingList>
            <SettingItem
              htmlFor="server-name"
              label={m['app.servers.settings.name']()}
            >
              <form.AppField name="name">
                {(field) => (
                  <field.TextField id="server-name" className="w-64" />
                )}
              </form.AppField>
            </SettingItem>
            <SettingItem
              label={
                <>
                  {m['app.servers.settings.version']()}
                  <span className="font-mono text-muted-foreground">
                    {[
                      software?.name ?? server.software,
                      server.softwareVersion,
                      server.gameVersion,
                    ]
                      .filter(Boolean)
                      .join(' · ')}
                  </span>
                </>
              }
            >
              <Button
                type="button"
                variant="outline"
                size="sm"
                disabled={!software}
                onClick={() => setChanging(true)}
              >
                <ArrowsClockwiseIcon data-icon="inline-start" />
                {m['app.servers.change_version.title']()}
              </Button>
            </SettingItem>
          </SettingList>
          <form.AppForm>
            <form.SaveActions state={state} error={update.error} />
          </form.AppForm>
        </SettingsSection>
      </form>
      {software && (
        <ChangeVersionDialog
          server={server}
          software={software}
          open={changing}
          onOpenChange={setChanging}
        />
      )}
    </>
  );
}

function DangerSettings({ server }: { server: Server }) {
  const busy = isBusy(server.status);

  return (
    <SettingsSection title={m['app.servers.settings.danger']()}>
      <SettingList>
        <SettingItem
          label={m['app.servers.settings.delete']()}
          description={
            busy
              ? m['app.servers.settings.stop_to_delete']()
              : m['app.servers.settings.delete_hint']()
          }
        >
          <Button
            variant="destructive"
            size="sm"
            disabled={busy}
            onClick={() => removeStore.actions.open(server)}
          >
            <TrashIcon data-icon="inline-start" />
            {m['app.servers.action.delete']()}
          </Button>
        </SettingItem>
      </SettingList>
    </SettingsSection>
  );
}
