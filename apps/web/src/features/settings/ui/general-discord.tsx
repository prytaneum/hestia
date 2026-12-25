import {
  PRESENCE_STYLES,
  type PresenceInfo,
  type PresenceSettings,
  type PresenceStyle,
} from '@/api/presence';
import { ErrorText } from '@/components/error-text';
import { OptionSelect } from '@/components/option-select';
import { QueryState } from '@/components/query-state';
import { SettingItem, SettingList } from '@/components/setting-item';
import { SettingsSection } from '@/components/settings-section';
import { Skeleton } from '@/components/ui/skeleton';
import { Switch } from '@/components/ui/switch';
import { m } from '@/paraglide/messages.js';

import { usePresence, useSetPresence } from '../queries/presence';

const STYLE_LABELS: Record<PresenceStyle, string> = {
  minecraft: 'Minecraft',
  hestia: 'Hestia',
};

const styles = PRESENCE_STYLES.map((value) => ({
  value,
  label: STYLE_LABELS[value],
}));

export function DiscordSettings() {
  const presence = usePresence();

  return (
    <SettingsSection title={m['app.settings.discord.legend']()}>
      <QueryState query={presence} pending={<Skeleton className="h-48" />}>
        {(info) => <PresenceForm info={info} />}
      </QueryState>
    </SettingsSection>
  );
}

function PresenceForm({ info }: { info: PresenceInfo }) {
  const save = useSetPresence();
  const { settings } = info;
  const detected = info.detection && settings.style === 'minecraft';
  const change = (next: Partial<PresenceSettings>) =>
    save.mutate({ ...settings, ...next });

  return (
    <>
      <SettingList>
        <SettingItem
          htmlFor="discord-enabled"
          label={m['app.settings.discord.enabled']()}
          description={m['app.settings.discord.enabled_hint']()}
        >
          <Switch
            id="discord-enabled"
            checked={settings.enabled}
            disabled={save.isPending}
            onCheckedChange={(enabled) => change({ enabled })}
          />
        </SettingItem>
        <SettingItem
          htmlFor="discord-style"
          label={m['app.settings.discord.style']()}
          description={
            info.detection
              ? m['app.settings.discord.style_hint_detection']()
              : m['app.settings.discord.style_hint']()
          }
        >
          <OptionSelect
            id="discord-style"
            options={styles}
            value={settings.style}
            disabled={!settings.enabled || save.isPending}
            onChange={(style) => change({ style })}
          />
        </SettingItem>
        <SettingItem
          htmlFor="discord-details"
          label={m['app.settings.discord.details']()}
          description={
            detected
              ? m['app.settings.discord.details_hint_detection']()
              : m['app.settings.discord.details_hint']()
          }
        >
          <Switch
            id="discord-details"
            checked={settings.details && !detected}
            disabled={!settings.enabled || detected || save.isPending}
            onCheckedChange={(details) => change({ details })}
          />
        </SettingItem>
      </SettingList>
      <ErrorText error={save.error} />
    </>
  );
}
