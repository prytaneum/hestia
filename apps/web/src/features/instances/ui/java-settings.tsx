import type { InstanceUpdate } from '@/api/instance';
import { SavedInput } from '@/components/save/saved-input';
import { SettingItem, SettingList } from '@/components/setting-item';
import { SettingsSection } from '@/components/settings-section';
import { RuntimeSelect } from '@/features/java';
import { m } from '@/paraglide/messages.js';

import { formatResolution, parseResolution } from '../model/resolution';
import type { SettingsSectionProps } from '../model/sections';
import { instanceUpdate } from '../model/update';
import { useUpdateInstance } from '../queries/instances';

function parsePositive(value: string): number | null | undefined {
  if (!value) return null;
  const parsed = Number(value);
  return Number.isInteger(parsed) && parsed > 0 ? parsed : undefined;
}

export function JavaSettings({ instance, busy }: SettingsSectionProps) {
  const update = useUpdateInstance(instance.id);
  const save = (patch: Partial<InstanceUpdate>) =>
    update.mutateAsync(instanceUpdate(instance, patch));

  return (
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
          <RuntimeSelect
            id="instance-runtime"
            value={instance.javaRuntime}
            disabled={busy || update.isPending}
            onChange={(javaRuntime) => save({ javaRuntime })}
          />
        </SettingItem>
        <SettingItem
          htmlFor="instance-memory"
          label={m['app.instances.settings.memory']()}
          description={m['app.instances.settings.memory_hint']()}
        >
          <SavedInput
            id="instance-memory"
            type="number"
            trailing
            placeholder="2048"
            disabled={busy}
            value={instance.memoryMax ? String(instance.memoryMax) : ''}
            validate={(value) =>
              parsePositive(value) === undefined
                ? m['app.instances.settings.memory_invalid']()
                : null
            }
            onSave={(value) =>
              save({ memoryMax: parsePositive(value) ?? null })
            }
          />
        </SettingItem>
        <SettingItem
          htmlFor="instance-jvm-args"
          label={m['app.instances.settings.jvm_args']()}
          description={m['app.instances.settings.jvm_args_hint']()}
        >
          <SavedInput
            id="instance-jvm-args"
            trailing
            mono
            placeholder="-XX:+UseG1GC"
            disabled={busy}
            value={instance.jvmArgs?.join(' ') ?? ''}
            onSave={(value) => {
              const args = value.split(/\s+/).filter(Boolean);
              return save({ jvmArgs: args.length > 0 ? args : null });
            }}
          />
        </SettingItem>
        <SettingItem
          htmlFor="instance-resolution"
          label={m['app.instances.settings.resolution']()}
          description={m['app.instances.settings.resolution_hint']()}
        >
          <SavedInput
            id="instance-resolution"
            trailing
            mono
            className="w-32"
            placeholder="854×480"
            disabled={busy}
            value={formatResolution(instance.resolution)}
            validate={(value) =>
              parseResolution(value) === undefined
                ? m['app.instances.settings.resolution_invalid']()
                : null
            }
            onSave={(value) =>
              save({ resolution: parseResolution(value) ?? null })
            }
          />
        </SettingItem>
      </SettingList>
    </SettingsSection>
  );
}
