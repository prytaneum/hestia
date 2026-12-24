import {
  ArchiveIcon,
  ArrowsClockwiseIcon,
  CalendarBlankIcon,
  type Icon,
  PencilSimpleIcon,
  PlayIcon,
  PlusIcon,
  PowerIcon,
  TerminalWindowIcon,
  TrashIcon,
} from '@phosphor-icons/react';
import { cn } from 'cn';

import type { Server, Task } from '@/api/server';
import { ActionMenu } from '@/components/action-menu';
import { EmptyState } from '@/components/empty-state';
import { QueryState } from '@/components/query-state';
import { SettingsSection } from '@/components/settings-section';
import { Thumbnail } from '@/components/thumbnail';
import { Button } from '@/components/ui/button';
import {
  Item,
  ItemActions,
  ItemContent,
  ItemDescription,
  ItemTitle,
} from '@/components/ui/item';
import { Skeleton } from '@/components/ui/skeleton';
import { Switch } from '@/components/ui/switch';
import { useRemote } from '@/features/daemon';
import { useMinuteTick } from '@/hooks/use-minute-tick';
import { errorMessage } from '@/lib/errors';
import { formatMoment, formatRelative, timeZone } from '@/lib/format';
import { m } from '@/paraglide/messages.js';

import {
  type ActionKind,
  actionLabel,
  describeTask,
  nextTask,
} from '../model/schedule';
import { useRunTask, useServerTasks, useToggleTask } from '../queries/tasks';
import type { ServerSettingsProps } from '../registry';
import { taskStore } from '../store';

const ICONS: Record<ActionKind, Icon> = {
  backup: ArchiveIcon,
  restart: ArrowsClockwiseIcon,
  stop: PowerIcon,
  start: PlayIcon,
  command: TerminalWindowIcon,
};

export function ServerScheduleSettings({ server }: ServerSettingsProps) {
  const online = useRemote(server.remote)?.state === 'connected';
  const tasks = useServerTasks(server, online);
  useMinuteTick();
  const add = (
    <Button
      size="sm"
      onClick={() => taskStore.actions.open('edit', server, null)}
    >
      <PlusIcon data-icon="inline-start" />
      {m['app.servers.schedule.add']()}
    </Button>
  );

  return (
    <QueryState
      query={tasks}
      pending={<Skeleton className="h-40" />}
      empty={
        <EmptyState
          className="h-full"
          icon={<CalendarBlankIcon />}
          title={m['app.servers.schedule.empty_title']()}
          description={m['app.servers.schedule.empty_description']()}
          action={add}
        />
      }
    >
      {(list) => (
        <SettingsSection
          title={m['app.servers.settings.schedule']()}
          description={<NextRun task={nextTask(list)} />}
          actions={add}
        >
          <div className="divide-y divide-border border border-border">
            {list.map((task) => (
              <TaskRow key={task.id} server={server} task={task} />
            ))}
          </div>
        </SettingsSection>
      )}
    </QueryState>
  );
}

function NextRun({ task }: { task: Task | undefined }) {
  return (
    <>
      {task?.next && (
        <>
          {m['app.servers.schedule.next']()}{' '}
          <span className="text-foreground">
            {m['app.servers.schedule.next_run']({
              task: actionLabel[task.action.kind](),
              time: formatMoment(task.next),
            })}
          </span>
          {' · '}
        </>
      )}
      {m['app.servers.schedule.zone']({ zone: timeZone() })}
    </>
  );
}

function TaskRow({ server, task }: { server: Server; task: Task }) {
  const toggle = useToggleTask(server);
  const run = useRunTask(server);
  const { action, last, next } = task;
  const enabled = toggle.isPending ? toggle.variables.enabled : task.enabled;
  const dimmed = !enabled && 'opacity-50';

  return (
    <Item size="sm">
      <div className={cn('flex min-w-0 flex-1 items-center gap-2.5', dimmed)}>
        <Thumbnail icon={ICONS[action.kind]} />
        <ItemContent className="min-w-0">
          <ItemTitle className="max-w-full">
            {actionLabel[action.kind]()}
            {action.kind === 'command' && (
              <span className="truncate font-mono font-normal text-muted-foreground">
                {action.command}
              </span>
            )}
          </ItemTitle>
          <ItemDescription className="line-clamp-1">
            {describeTask(task)}
          </ItemDescription>
        </ItemContent>
      </div>
      <ItemActions>
        <div
          className={cn(
            'mr-1 flex flex-col gap-1 text-right tabular-nums',
            dimmed,
          )}
        >
          <span title={next ? formatMoment(next) : undefined}>
            {nextLabel(task)}
          </span>
          {last && <LastRun last={last} />}
        </div>
        <Switch
          size="sm"
          aria-label={m['app.servers.schedule.enabled']()}
          checked={enabled ?? false}
          disabled={toggle.isPending}
          onCheckedChange={(checked) =>
            toggle.mutate({ id: task.id, enabled: checked })
          }
        />
        <ActionMenu
          actions={[
            {
              id: 'run',
              label: m['app.servers.schedule.run'](),
              icon: PlayIcon,
              onSelect: () => run.mutate(task),
              disabled: task.running,
            },
            {
              id: 'edit',
              label: m['app.action.edit'](),
              icon: PencilSimpleIcon,
              onSelect: () => taskStore.actions.open('edit', server, task),
            },
            {
              id: 'delete',
              label: m['app.servers.action.delete'](),
              icon: TrashIcon,
              onSelect: () => taskStore.actions.open('remove', server, task),
              destructive: true,
            },
          ]}
        />
      </ItemActions>
    </Item>
  );
}

function LastRun({ last }: { last: NonNullable<Task['last']> }) {
  const time = formatRelative(last.at);
  if (!last.error) {
    return (
      <span className="text-muted-foreground" title={formatMoment(last.at)}>
        {m['app.servers.schedule.ran']({ time })}
      </span>
    );
  }
  const text = m['app.servers.schedule.failed']({
    time,
    reason: errorMessage(last.error),
  });
  return (
    <span
      className="max-w-64 truncate text-destructive"
      title={last.error.detail}
    >
      {text}
    </span>
  );
}

function nextLabel({ enabled, running, next }: Task): string {
  if (running) return m['app.servers.schedule.running']();
  return enabled && next
    ? formatRelative(next)
    : m['app.servers.schedule.off']();
}
