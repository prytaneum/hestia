import { MonitorIcon } from '@phosphor-icons/react';

import { SettingItem, SettingList } from '@/components/setting-item';
import { SettingsSection } from '@/components/settings-section';
import { FieldGroup } from '@/components/ui/field';
import { ToggleGroup, ToggleGroupItem } from '@/components/ui/toggle-group';
import { useRegistry } from '@/lib/registry';
import { m } from '@/paraglide/messages.js';

import { SYSTEM } from '../model/preference';
import { themes } from '../registry';
import { useThemePreference } from '../store';

export function AppearanceSection() {
  return (
    <FieldGroup>
      <SettingsSection title={m['app.theme.legend']()}>
        <SettingList>
          <SettingItem
            label={m['app.theme.label']()}
            description={m['app.theme.hint']()}
          >
            <ThemePicker />
          </SettingItem>
        </SettingList>
      </SettingsSection>
    </FieldGroup>
  );
}

function ThemePicker() {
  const { preference, choose } = useThemePreference();
  const options = [
    { id: SYSTEM, label: m['app.theme.system'](), icon: MonitorIcon },
    ...useRegistry(themes).map((theme) => ({
      id: theme.id,
      label: theme.label(),
      icon: theme.icon,
    })),
  ];

  return (
    <ToggleGroup
      variant="outline"
      spacing={0}
      aria-label={m['app.theme.label']()}
      value={[preference]}
      onValueChange={([next]) => {
        if (next) choose(next);
      }}
    >
      {options.map(({ id, label, icon: OptionIcon }) => (
        <ToggleGroupItem key={id} value={id} aria-label={label} title={label}>
          <OptionIcon weight={id === preference ? 'fill' : 'regular'} />
        </ToggleGroupItem>
      ))}
    </ToggleGroup>
  );
}
