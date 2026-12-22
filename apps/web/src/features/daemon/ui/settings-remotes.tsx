import {
  ArrowClockwiseIcon,
  LinkBreakIcon,
  PlusIcon,
} from '@phosphor-icons/react';
import { useState } from 'react';

import type { Remote } from '@/api/daemon';
import { ActionMenu } from '@/components/action-menu';
import { QueryState } from '@/components/query-state';
import { SettingItem, SettingList } from '@/components/setting-item';
import { SettingsSection } from '@/components/settings-section';
import { StatusDot } from '@/components/status-dot';
import { Button } from '@/components/ui/button';
import { errorMessage } from '@/lib/errors';
import { m } from '@/paraglide/messages.js';

import { linkLabel, linkTone, remoteAddress } from '../model/remote';
import { useRemotes, useRetryRemote } from '../queries/remotes';
import { ConnectDialog } from './connect-dialog';
import { DisconnectDialog } from './disconnect-dialog';

export function RemotesSettings() {
  const remotes = useRemotes();
  const [connecting, setConnecting] = useState(false);

  return (
    <SettingsSection
      title={m['app.daemon.remotes.legend']()}
      description={m['app.daemon.remotes.description']()}
      actions={
        <Button variant="outline" size="sm" onClick={() => setConnecting(true)}>
          <PlusIcon data-icon="inline-start" weight="bold" />
          {m['app.daemon.connect.submit']()}
        </Button>
      }
    >
      <QueryState query={remotes}>
        {(list) => (
          <SettingList>
            {list
              .filter((remote) => !remote.local)
              .map((remote) => (
                <RemoteItem key={remote.name} remote={remote} />
              ))}
          </SettingList>
        )}
      </QueryState>
      <ConnectDialog open={connecting} onOpenChange={setConnecting} />
    </SettingsSection>
  );
}

function RemoteItem({ remote }: { remote: Remote }) {
  const retry = useRetryRemote();
  const [disconnecting, setDisconnecting] = useState(false);

  return (
    <SettingItem
      label={remote.name}
      description={
        <>
          <span className="font-mono">{remoteAddress(remote)}</span>
          {` · ${
            remote.state === 'unreachable'
              ? errorMessage(remote.error)
              : linkLabel(remote)
          }`}
        </>
      }
    >
      <StatusDot tone={linkTone(remote)} />
      <ActionMenu
        actions={[
          {
            id: 'retry',
            label: m['app.action.retry'](),
            icon: ArrowClockwiseIcon,
            onSelect: () => retry.mutate(remote.name),
            disabled: remote.state !== 'unreachable',
          },
          {
            id: 'disconnect',
            label: m['app.daemon.disconnect.submit'](),
            icon: LinkBreakIcon,
            onSelect: () => setDisconnecting(true),
            destructive: true,
          },
        ]}
      />
      <DisconnectDialog
        name={remote.name}
        open={disconnecting}
        onOpenChange={setDisconnecting}
      />
    </SettingItem>
  );
}
