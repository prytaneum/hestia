import { useAppForm } from '@/components/form/use-app-form';
import { useDirtyReport } from '@/components/form/use-dirty-report';
import { useSaveState } from '@/components/save/use-save-state';
import { SettingItem, SettingList } from '@/components/setting-item';
import { SettingsSection } from '@/components/settings-section';
import { RuntimeSelect } from '@/features/java';
import { m } from '@/paraglide/messages.js';

import { javaFormSchema, javaFormValues } from '../model/java-form';
import type { SettingsSectionProps } from '../model/sections';
import { instanceUpdate } from '../model/update';
import { useUpdateInstance } from '../queries/instances';

export function JavaSettings({
  instance,
  busy,
  onDirtyChange,
}: SettingsSectionProps) {
  const update = useUpdateInstance(instance.id);
  const { state, run } = useSaveState();

  const form = useAppForm({
    defaultValues: javaFormValues(instance),
    validators: { onChange: javaFormSchema },
    listeners: {
      onChange: () => {
        if (update.isError) update.reset();
      },
    },
    onSubmit: ({ value, formApi }) =>
      run(async () => {
        const saved = await update.mutateAsync(
          instanceUpdate(instance, javaFormSchema.parse(value)),
        );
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
        title={m['app.instances.settings.java']()}
        description={
          busy
            ? m['app.instances.settings.stop_to_change']()
            : m['app.instances.settings.applies_on_start']()
        }
      >
        <SettingList>
          <SettingItem
            htmlFor="instance-runtime"
            label={m['app.instances.settings.runtime']()}
            description={m['app.instances.settings.runtime_hint']()}
          >
            <form.Field name="javaRuntime">
              {(field) => (
                <RuntimeSelect
                  id="instance-runtime"
                  value={field.state.value}
                  disabled={busy}
                  onChange={field.handleChange}
                />
              )}
            </form.Field>
          </SettingItem>
          <SettingItem
            htmlFor="instance-memory"
            label={m['app.instances.settings.memory']()}
            description={m['app.instances.settings.memory_hint']()}
          >
            <form.AppField name="memoryMax">
              {(field) => (
                <field.TextField
                  id="instance-memory"
                  numeric
                  className="w-24"
                  placeholder="2048"
                  disabled={busy}
                />
              )}
            </form.AppField>
          </SettingItem>
          <SettingItem
            htmlFor="instance-jvm-args"
            label={m['app.instances.settings.jvm_args']()}
            description={m['app.instances.settings.jvm_args_hint']()}
          >
            <form.AppField name="jvmArgs">
              {(field) => (
                <field.TextField
                  id="instance-jvm-args"
                  mono
                  className="w-64"
                  placeholder="-XX:+UseG1GC"
                  disabled={busy}
                />
              )}
            </form.AppField>
          </SettingItem>
          <SettingItem
            htmlFor="instance-resolution"
            label={m['app.instances.settings.resolution']()}
            description={m['app.instances.settings.resolution_hint']()}
          >
            <form.AppField name="resolution">
              {(field) => (
                <field.TextField
                  id="instance-resolution"
                  mono
                  className="w-32"
                  placeholder="854×480"
                  disabled={busy}
                />
              )}
            </form.AppField>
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
  );
}
