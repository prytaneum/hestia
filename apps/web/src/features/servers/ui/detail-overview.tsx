import type { Server } from '@/api/server';
import { SideCard } from '@/components/detail/side-card';
import { Stat } from '@/components/detail/stat';
import { UsagePanel } from '@/components/metrics/usage-panel';
import { Button } from '@/components/ui/button';
import { remoteLabel, useRemote } from '@/features/daemon';
import { useMinuteTick } from '@/hooks/use-minute-tick';
import {
  formatBytes,
  formatDate,
  formatProgress,
  formatRelative,
} from '@/lib/format';
import { m } from '@/paraglide/messages.js';

import { serverAddress } from '../model/address';
import { memoryBytes } from '../model/memory';
import { actionLabel, nextTask } from '../model/schedule';
import { USAGE_WINDOW_MS } from '../model/usage';
import { useOnlinePlayers } from '../queries/players';
import { useServerDisk } from '../queries/servers';
import { useSoftwareName, useSoftwareUpdate } from '../queries/software';
import { useUsageHistory } from '../queries/stats';
import { useServerTasks } from '../queries/tasks';
import type { ServerTabProps } from '../registry';
import { changeStore, settingsStore } from '../store';
import { ConsoleCard } from './detail-console';
import { ServerPackCard } from './detail-pack-card';

export function ServerOverviewTab({ server, remote }: ServerTabProps) {
  const software = useSoftwareName(server);
  const samples = useUsageHistory(server);
  const disk = useServerDisk(server);
  const players = useOnlinePlayers(server);

  return (
    <div className="grid flex-1 gap-6 lg:grid-cols-[1fr_260px]">
      <div className="flex min-w-0 flex-col gap-4">
        <UsagePanel
          samples={samples}
          span={USAGE_WINDOW_MS}
          memoryLimit={memoryBytes(server.memoryMax)}
          live={
            remote.state === 'connected' && server.status.state === 'running'
          }
          endedNote={(minutes) => m['app.servers.overview.ended']({ minutes })}
        />
        <ConsoleCard server={server} remote={remote} />
      </div>

      <div className="flex flex-col gap-4">
        <ServerPackCard server={server} remote={remote} />
        <SideCard title={m['app.servers.overview.details']()}>
          <div className="divide-y divide-border">
            <Stat
              label={m['app.servers.overview.address']()}
              value={
                <span className="break-all select-text">
                  {serverAddress(server, remote)}
                </span>
              }
            />
            {players && (
              <Stat
                label={m['app.servers.tabs.players']()}
                value={formatProgress(players.count, players.max, 'count')}
              />
            )}
            <Stat
              label={m['app.servers.overview.software']()}
              value={
                <span className="flex flex-col items-end gap-0.5">
                  {[software, server.softwareVersion].filter(Boolean).join(' ')}
                  <SoftwareUpdate server={server} />
                </span>
              }
            />
            <Stat
              label={m['app.servers.overview.version']()}
              value={server.gameVersion}
            />
            <Stat
              label={m['app.servers.overview.runs_on']()}
              value={remoteLabel(remote)}
            />
            <Stat
              label={m['app.servers.overview.memory']()}
              value={formatBytes(memoryBytes(server.memoryMax))}
            />
            <Stat
              label={m['app.servers.overview.disk']()}
              value={disk === undefined ? '—' : formatBytes(disk)}
            />
            <NextTask server={server} />
            <Stat
              label={m['app.servers.overview.created']()}
              value={formatDate(server.createdAt)}
            />
          </div>
        </SideCard>
      </div>
    </div>
  );
}

function NextTask({ server }: { server: Server }) {
  const connected = useRemote(server.remote)?.state === 'connected';
  const task = nextTask(useServerTasks(server, connected).data ?? []);
  useMinuteTick();
  return (
    <Stat
      label={m['app.servers.overview.next_task']()}
      value={
        <Button
          variant="link"
          size="xs"
          className="h-auto p-0 font-sans"
          onClick={() => settingsStore.actions.open(server, 'schedule')}
        >
          {task?.next
            ? `${actionLabel[task.action.kind]()} ${formatRelative(task.next)}`
            : m['app.servers.overview.no_task']()}
        </Button>
      }
    />
  );
}

function SoftwareUpdate({ server }: { server: Server }) {
  const update = useSoftwareUpdate(server);
  if (!update) return null;
  return (
    <Button
      variant="link"
      size="xs"
      className="h-auto p-0 font-sans text-ember"
      onClick={() => changeStore.actions.open(server, update.id)}
    >
      {m['app.servers.change_software.outdated']({ version: update.id })}
    </Button>
  );
}
