import type { JavaVersions, Server } from '@/api/server';
import { useAppForm } from '@/components/form/use-app-form';
import { useDirtyReport } from '@/components/form/use-dirty-report';
import { OptionSelect } from '@/components/option-select';
import { useSaveState } from '@/components/save/use-save-state';
import { SettingItem, SettingList } from '@/components/setting-item';
import { SettingsSection } from '@/components/settings-section';
import { m } from '@/paraglide/messages.js';

import {
  AUTOMATIC_JAVA,
  javaFormSchema,
  javaFormValues,
} from '../model/settings-forms';
import { useJavaVersions, useUpdateServer } from '../queries/servers';
import type { ServerSettingsProps } from '../registry';

export function ServerJavaSettings({
  server,
  onDirtyChange,
}: ServerSettingsProps) {
  const update = useUpdateServer(server);
  const versions = useJavaVersions(server).data;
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
          {versions !== null && (
            <form.Field name="java">
              {(field) => (
                <SettingItem
                  htmlFor="server-java"
                  label={m['app.servers.settings.java_version']()}
                  description={
                    <JavaHint
                      server={server}
                      value={field.state.value}
                      required={versions?.required}
                    />
                  }
                >
                  <OptionSelect
                    id="server-java"
                    className="w-48"
                    options={javaOptions(versions, field.state.value)}
                    value={field.state.value}
                    onChange={field.handleChange}
                  />
                </SettingItem>
              )}
            </form.Field>
          )}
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

function javaOptions(versions: JavaVersions | undefined, chosen: string) {
  const majors = new Set(versions?.available.map(String));
  if (chosen !== AUTOMATIC_JAVA) majors.add(chosen);
  return [
    {
      value: AUTOMATIC_JAVA,
      label: versions
        ? m['app.servers.settings.java_automatic_version']({
            major: String(versions.required),
          })
        : m['app.servers.settings.java_automatic'](),
    },
    ...[...majors]
      .sort((a, b) => Number(b) - Number(a))
      .map((major) => ({ value: major, label: `Java ${major}` })),
  ];
}

function JavaHint({
  server,
  value,
  required,
}: {
  server: Server;
  value: string;
  required: number | undefined;
}) {
  if (
    value === AUTOMATIC_JAVA ||
    required === undefined ||
    value === String(required)
  ) {
    return m['app.servers.settings.java_hint']();
  }
  return (
    <span className="text-warning">
      {m['app.servers.settings.java_mismatch']({
        version: server.gameVersion,
        major: String(required),
      })}
    </span>
  );
}
