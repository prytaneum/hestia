import {
  ArchiveIcon,
  CalendarBlankIcon,
  ClockCounterClockwiseIcon,
  ClockIcon,
  HardDrivesIcon,
  type Icon,
} from '@phosphor-icons/react';
import { useNavigate } from '@tanstack/react-router';

import type { Backups, Server, Task } from '@/api/server';
import { EmptyState } from '@/components/empty-state';
import { QueryState } from '@/components/query-state';
import { Button } from '@/components/ui/button';
import { Skeleton } from '@/components/ui/skeleton';
import { Spinner } from '@/components/ui/spinner';
import { VirtualList } from '@/components/virtual-list';
import { useMinuteTick } from '@/hooks/use-minute-tick';
import { capitalize, formatBytes, formatRelative } from '@/lib/format';
import { m } from '@/paraglide/messages.js';

import { backupTitle, isFinished, totalSize } from '../model/backups';
import { backupTasks, describeSchedule, nextTask } from '../model/schedule';
import {
  useCreateBackup,
  useRestoringBackup,
  useServerBackups,
} from '../queries/backups';
import { useServerTasks } from '../queries/tasks';
import type { ServerTabProps } from '../registry';
import { backupStore, taskStore } from '../store';
import {
  RemoveBackupDialog,
  RestoreBackupDialog,
  ServerFromBackupDialog,
} from './backups-dialogs';
import { BackupRow } from './backups-row';
import { RemoteOffline } from './remote-offline';
import { TaskDialog } from './schedule-dialog';

const ROW_ESTIMATE = 57;

export function ServerBackupsTab({ server, remote }: ServerTabProps) {
  const online = remote.state === 'connected';
  const backups = useServerBackups(server, online);
  const tasks = useServerTasks(server, online).data ?? [];
  const restoring = useRestoringBackup(server);
  useMinuteTick();

  if (!online) return <RemoteOffline remote={remote} />;

  const running = backups.data?.backups.some(
    ({ state }) => state === 'running',
  );
  const busy = running || restoring !== undefined;

  return (
    <div className="flex min-h-0 flex-1 flex-col gap-3">
      <QueryState
        query={backups}
        pending={<Skeleton className="h-40" />}
        isEmpty={(data) => data.backups.length === 0}
        empty={
          <EmptyState
            className="flex-1"
            icon={<ArchiveIcon />}
            title={m['app.servers.backups.empty_title']()}
            description={m['app.servers.backups.empty_description']()}
            action={<BackupActions server={server} tasks={tasks} busy={busy} />}
          />
        }
      >
        {(data) => (
          <>
            <Summary data={data} tasks={tasks} />
            <div className="flex items-center gap-2">
              <span className="mr-auto text-muted-foreground">
                {automaticLabel(backupTasks(tasks))}
              </span>
              <BackupActions
                server={server}
                tasks={tasks}
                busy={busy}
                size="sm"
              />
            </div>
            <VirtualList
              items={data.backups}
              getKey={(backup) => backup.id}
              estimateSize={ROW_ESTIMATE}
              renderItem={(backup) => (
                <BackupRow
                  remote={server.remote}
                  backup={backup}
                  busy={restoring === backup.id}
                >
                  <Button
                    variant="outline"
                    size="sm"
                    disabled={busy}
                    onClick={() =>
                      isFinished(backup) &&
                      backupStore.actions.open('restore', {
                        remote: server.remote,
                        backup,
                      })
                    }
                  >
                    <ClockCounterClockwiseIcon data-icon="inline-start" />
                    {m['app.servers.backups.restore']()}
                  </Button>
                </BackupRow>
              )}
            />
          </>
        )}
      </QueryState>
      <RestoreBackupDialog server={server} />
      <ServerFromBackupDialog />
      <RemoveBackupDialog />
      <TaskDialog server={server} />
    </div>
  );
}

function BackupActions({
  server,
  tasks,
  busy,
  size,
}: {
  server: Server;
  tasks: Task[];
  busy: boolean;
  size?: 'sm';
}) {
  const navigate = useNavigate();
  const create = useCreateBackup(server);
  const scheduled = tasks.filter(({ action }) => action.kind === 'backup');
  const pending = busy || create.isPending;

  const schedule = () => {
    if (scheduled.length > 1 || scheduled.some(({ enabled }) => !enabled)) {
      navigate({
        to: '/servers/$remote/$serverId',
        params: { remote: server.remote, serverId: server.id },
        search: { tab: 'schedule' },
      });
      return;
    }
    taskStore.actions.open('edit', scheduled.at(0) ?? null);
  };

  return (
    <>
      <Button variant="outline" size={size} onClick={schedule}>
        <ClockIcon data-icon="inline-start" />
        {m['app.servers.backups.schedule']()}
      </Button>
      <Button size={size} disabled={pending} onClick={() => create.mutate()}>
        {pending ? (
          <Spinner data-icon="inline-start" />
        ) : (
          <ArchiveIcon data-icon="inline-start" />
        )}
        {m['app.servers.backups.create']()}
      </Button>
    </>
  );
}

function Summary({
  data: { backups, available },
  tasks,
}: {
  data: Backups;
  tasks: Task[];
}) {
  const finished = backups.filter(isFinished);
  const last = finished.at(0);
  const next = nextTask(backupTasks(tasks));

  return (
    <div className="grid grid-cols-3 gap-3">
      <SummaryCard
        label={m['app.servers.backups.last']()}
        icon={ClockCounterClockwiseIcon}
        value={
          last
            ? capitalize(formatRelative(last.createdAt))
            : m['app.servers.backups.never']()
        }
        note={last && backupTitle(last)}
      />
      <SummaryCard
        label={m['app.servers.backups.next']()}
        icon={CalendarBlankIcon}
        value={
          next?.next
            ? capitalize(formatRelative(next.next))
            : m['app.servers.backups.off']()
        }
        note={
          next
            ? describeSchedule(next.schedule)
            : m['app.servers.backups.not_scheduled']()
        }
      />
      <SummaryCard
        label={m['app.servers.backups.space']()}
        icon={HardDrivesIcon}
        value={formatBytes(totalSize(finished))}
        note={[
          m['app.servers.backups.count']({ count: finished.length }),
          available !== null &&
            m['app.servers.backups.free']({ size: formatBytes(available) }),
        ]
          .filter(Boolean)
          .join(' · ')}
      />
    </div>
  );
}

function SummaryCard({
  label,
  icon: Glyph,
  value,
  note,
}: {
  label: string;
  icon: Icon;
  value: string;
  note?: string;
}) {
  return (
    <div className="min-w-0 border border-border px-4 py-3.5">
      <div className="flex items-center gap-2 text-sm font-medium text-muted-foreground">
        {label}
        <Glyph className="ml-auto size-4.5" aria-hidden />
      </div>
      <div className="mt-0.5 truncate text-2xl leading-9 font-bold tracking-tight tabular-nums">
        {value}
      </div>
      <div className="mt-1 truncate text-muted-foreground" title={note}>
        {note}
      </div>
    </div>
  );
}

function automaticLabel(tasks: Task[]): string {
  if (tasks.length === 0) return m['app.servers.backups.none_scheduled']();
  const [{ action }] = tasks;
  return tasks.length === 1 && action.kind === 'backup'
    ? m['app.servers.backups.keeps']({ count: String(action.keep) })
    : m['app.servers.backups.automatic']();
}
