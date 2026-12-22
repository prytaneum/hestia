import {
  DesktopTowerIcon,
  HardDrivesIcon,
  LinkBreakIcon,
} from '@phosphor-icons/react';
import { useState } from 'react';

import type { Remote } from '@/api/daemon';
import type { MachineStats } from '@/api/server';
import { ActionMenu } from '@/components/action-menu';
import {
  DisconnectDialog,
  linkLabel,
  RecoverButton,
  remoteLabel,
} from '@/features/daemon';
import { formatBytes, formatPercent } from '@/lib/format';
import { m } from '@/paraglide/messages.js';

import { useMachineStats } from '../queries/stats';

export function RemoteHeading({ remote }: { remote: Remote }) {
  const stats = useMachineStats(remote.name);
  const [disconnecting, setDisconnecting] = useState(false);
  const Icon = remote.local ? DesktopTowerIcon : HardDrivesIcon;
  const online = remote.state === 'connected';

  return (
    <div className="flex h-8 items-center gap-2">
      <Icon className="size-4 shrink-0 text-muted-foreground" />
      <h2 className="truncate text-sm font-semibold">{remoteLabel(remote)}</h2>
      <span className="truncate text-xs text-muted-foreground tabular-nums">
        {online ? stats && machineSummary(stats) : linkLabel(remote)}
      </span>
      <div className="ml-auto flex shrink-0 items-center gap-1">
        {remote.state === 'unreachable' && <RecoverButton remote={remote} />}
        {!remote.local && (
          <>
            <ActionMenu
              actions={[
                {
                  id: 'disconnect',
                  label: m['app.servers.action.disconnect'](),
                  icon: LinkBreakIcon,
                  onSelect: () => setDisconnecting(true),
                },
              ]}
            />
            <DisconnectDialog
              name={remote.name}
              open={disconnecting}
              onOpenChange={setDisconnecting}
            />
          </>
        )}
      </div>
    </div>
  );
}

function machineSummary({ cpu, memory, disk }: MachineStats): string {
  const capacity = ({ used, total }: { used: number; total: number }) =>
    `${formatBytes(used, total)} / ${formatBytes(total)}`;
  return [
    m['app.servers.machine.cpu']({ value: formatPercent(cpu / 100) }),
    m['app.servers.machine.memory']({ value: capacity(memory) }),
    disk && m['app.servers.machine.disk']({ value: capacity(disk) }),
  ]
    .filter(Boolean)
    .join(' · ');
}
