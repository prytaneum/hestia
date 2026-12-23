import { ErrorText } from '@/components/error-text';
import { QueryState } from '@/components/query-state';
import { SettingItem, SettingList } from '@/components/setting-item';
import { SettingsSection } from '@/components/settings-section';
import { StatusDot } from '@/components/status-dot';
import { FieldGroup } from '@/components/ui/field';
import { Switch } from '@/components/ui/switch';
import { m } from '@/paraglide/messages.js';

import { localStatusLabel, localStatusTone } from '../model/labels';
import { hasPaired, localDaemonFound } from '../model/servers-flag';
import {
  useDaemonAutostart,
  useSetDaemonAutostart,
} from '../queries/autostart';
import { useDaemonBinary } from '../queries/binary';
import { useRemotes } from '../queries/remotes';
import { useDaemonStatus, useStartDaemon } from '../queries/status';
import { useDaemonPreferences } from '../store';
import { BinaryItem } from './settings-binary';
import { RemotesSettings } from './settings-remotes';
import { StartButton } from './start-button';

export function DaemonSection() {
  const status = useDaemonStatus();
  const start = useStartDaemon();
  const binary = useDaemonBinary();
  const autostart = useDaemonAutostart();
  const setAutostart = useSetDaemonAutostart();
  const { serversOptIn, setServersOptIn } = useDaemonPreferences();
  const paired = hasPaired(useRemotes().data);
  const autostartAvailable = binary.data?.autostartAvailable ?? true;

  return (
    <FieldGroup className="gap-8">
      <SettingsSection
        title={m['app.daemon.settings.legend']()}
        description={m['app.daemon.settings.description']()}
      >
        <QueryState query={status}>
          {(local) => (
            <SettingList>
              <SettingItem
                label={m['app.daemon.settings.local_label']()}
                description={localStatusLabel(local)}
              >
                <StatusDot tone={localStatusTone(local)} />
                {local.state === 'stopped' && (
                  <StartButton
                    pending={start.isPending}
                    onStart={() => start.mutate()}
                  />
                )}
              </SettingItem>
              {binary.data !== undefined && (
                <BinaryItem status={local} binary={binary.data} />
              )}
              <SettingItem
                htmlFor="daemon-servers"
                label={m['app.daemon.settings.servers_label']()}
                description={
                  localDaemonFound(local)
                    ? m['app.daemon.settings.servers_hint_auto']()
                    : paired
                      ? m['app.daemon.settings.servers_hint_remote']()
                      : m['app.daemon.settings.servers_hint']()
                }
              >
                <Switch
                  id="daemon-servers"
                  checked={serversOptIn || paired || localDaemonFound(local)}
                  disabled={paired || localDaemonFound(local)}
                  onCheckedChange={setServersOptIn}
                />
              </SettingItem>
              {local.state !== 'not_installed' && (
                <SettingItem
                  htmlFor="daemon-autostart"
                  label={m['app.daemon.settings.autostart_label']()}
                  description={
                    autostartAvailable
                      ? m['app.daemon.settings.autostart_hint']()
                      : m['app.daemon.settings.autostart_unavailable']()
                  }
                >
                  <Switch
                    id="daemon-autostart"
                    checked={autostart.data ?? false}
                    disabled={
                      !autostartAvailable ||
                      autostart.isPending ||
                      setAutostart.isPending
                    }
                    onCheckedChange={(on) => setAutostart.mutate(on)}
                  />
                </SettingItem>
              )}
            </SettingList>
          )}
        </QueryState>
        <ErrorText error={start.error ?? binary.error ?? setAutostart.error} />
      </SettingsSection>
      <RemotesSettings />
    </FieldGroup>
  );
}
