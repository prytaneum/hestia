import { useAppForm } from '@/components/form/use-app-form';
import { useDirtyReport } from '@/components/form/use-dirty-report';
import { useSaveState } from '@/components/save/use-save-state';
import { SettingItem, SettingList } from '@/components/setting-item';
import { SettingsSection } from '@/components/settings-section';
import { m } from '@/paraglide/messages.js';

import { javaFormSchema, javaFormValues } from '../model/settings-forms';
import { useUpdateServer } from '../queries/servers';
import type { ServerSettingsProps } from '../registry';

export function ServerJavaSettings({
  server,
  onDirtyChange,
}: ServerSettingsProps) {
  const update = useUpdateServer(server);
  const { state, run } = useSaveState();

  const form = useAppForm({
    defaultValues: javaFormValues(server),
    validators: { onChange: javaFormSchema },
    listeners: {
      onChange: () => {
        if (update.isError) update.reset();
      },
    },
    onSubmit: ({ value, formApi }) =>
      run(async () => {
        const saved = await update.mutateAsync(javaFormSchema.parse(value));
        formApi.reset(javaFormValues(saved));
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
        title={m['app.servers.settings.java']()}
        description={m['app.servers.settings.applies_on_start']()}
      >
        <SettingList>
          <SettingItem
            htmlFor="server-memory"
            label={m['app.servers.settings.memory']()}
            description={m['app.servers.settings.memory_hint']()}
          >
            <form.AppField name="memoryMax">
              {(field) => (
                <field.TextField
                  id="server-memory"
                  numeric
                  mono
                  className="w-24"
                />
              )}
            </form.AppField>
          </SettingItem>
          <SettingItem
            htmlFor="server-jvm-args"
            label={m['app.servers.settings.jvm_args']()}
            description={m['app.servers.settings.jvm_args_hint']()}
          >
            <form.AppField name="jvmArgs">
              {(field) => (
                <field.TextField
                  id="server-jvm-args"
                  mono
                  className="w-64"
                  placeholder="-XX:+UseG1GC"
                />
              )}
            </form.AppField>
          </SettingItem>
        </SettingList>
        <form.AppForm>
          <form.SaveActions state={state} error={update.error} />
        </form.AppForm>
      </SettingsSection>
    </form>
  );
}
