import { useAppForm } from '@/components/form/use-app-form';
import { useDirtyReport } from '@/components/form/use-dirty-report';
import { useSaveState } from '@/components/save/use-save-state';
import { SettingItem, SettingList } from '@/components/setting-item';
import { SettingsSection } from '@/components/settings-section';
import { m } from '@/paraglide/messages.js';

import {
  changedPorts,
  networkFormSchema,
  networkFormValues,
  portHint,
  portLabel,
} from '../model/ports';
import { useUpdateServer } from '../queries/servers';
import type { ServerSettingsProps } from '../registry';

export function ServerNetworkSettings({
  server,
  onDirtyChange,
}: ServerSettingsProps) {
  const update = useUpdateServer(server);
  const { state, run } = useSaveState();

  const form = useAppForm({
    defaultValues: networkFormValues(server.ports),
    validators: { onChange: networkFormSchema },
    listeners: {
      onChange: () => {
        if (update.isError) update.reset();
      },
    },
    onSubmit: ({ value, formApi }) =>
      run(async () => {
        const { ports } = networkFormSchema.parse(value);
        const saved = await update.mutateAsync({
          ports: changedPorts(server.ports, ports),
        });
        formApi.reset(networkFormValues(saved.ports));
      }),
  });
  useDirtyReport(form, onDirtyChange);

  return (
    <form
      onSubmit={(event) => {
        event.preventDefault();
        void form.handleSubmit();
      }}
    >
      <SettingsSection
        title={m['app.servers.settings.network']()}
        description={m['app.servers.settings.applies_on_start']()}
      >
        <SettingList>
          {Object.keys(server.ports).map((name) => (
            <SettingItem
              key={name}
              htmlFor={`server-port-${name}`}
              label={portLabel(name)}
              description={portHint(name)}
            >
              <form.AppField name={`ports.${name}`}>
                {(field) => (
                  <field.TextField
                    id={`server-port-${name}`}
                    numeric
                    mono
                    className="w-24"
                  />
                )}
              </form.AppField>
            </SettingItem>
          ))}
        </SettingList>
        <form.AppForm>
          <form.SaveActions state={state} error={update.error} />
        </form.AppForm>
      </SettingsSection>
    </form>
  );
}
