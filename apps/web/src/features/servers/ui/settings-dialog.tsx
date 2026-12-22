import { GearSixIcon } from '@phosphor-icons/react';

import type { ServerRef } from '@/api/server';
import { SettingsDialog } from '@/components/settings-dialog';
import { Button } from '@/components/ui/button';
import { useRegistry } from '@/lib/registry';
import { m } from '@/paraglide/messages.js';

import { useServer } from '../queries/servers';
import { serverSettingsSections } from '../registry';
import { settingsStore, useSettingsDialog } from '../store';

export function ServerSettingsDialog() {
  const { target } = useSettingsDialog();
  return target && <ServerSettings target={target} />;
}

function ServerSettings({ target }: { target: ServerRef }) {
  const { isOpen, section, select, close } = useSettingsDialog();
  const server = useServer(target).data;
  const sections = useRegistry(serverSettingsSections);

  if (!server) return null;

  return (
    <SettingsDialog
      open={isOpen}
      onClose={close}
      title={m['app.servers.settings.title']({ name: server.name })}
      description={m['app.servers.settings.description']()}
      root={server.name}
      items={sections}
      active={section}
      onSelect={select}
    >
      {(item, onDirtyChange) => (
        <item.content server={server} onDirtyChange={onDirtyChange} />
      )}
    </SettingsDialog>
  );
}

export function SettingsButton({
  server,
  disabled,
}: {
  server: ServerRef;
  disabled?: boolean;
}) {
  const label = m['app.servers.action.settings']();

  return (
    <Button
      variant="outline"
      size="icon"
      aria-label={label}
      title={label}
      disabled={disabled}
      onClick={() => settingsStore.actions.open(server)}
    >
      <GearSixIcon />
    </Button>
  );
}
