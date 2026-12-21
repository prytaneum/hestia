import {
  ArrowSquareOutIcon,
  CursorClickIcon,
  PlayIcon,
} from '@phosphor-icons/react';
import { useNavigate } from '@tanstack/react-router';

import type { Instance, InstanceStatus } from '@/api/instance';
import { ActionItems } from '@/components/action-items';
import { QueryState } from '@/components/query-state';
import {
  ContextMenu,
  ContextMenuContent,
  ContextMenuItem,
  ContextMenuSeparator,
  ContextMenuTrigger,
} from '@/components/ui/context-menu';
import { Skeleton } from '@/components/ui/skeleton';
import {
  InstanceIcon,
  isBusy,
  isPreparing,
  LaunchBar,
  stageLabel,
  targetIcon,
  useInstanceStatuses,
  useLatestPlays,
  useLaunchInstance,
  useLoaderName,
} from '@/features/instances';
import { formatRelative } from '@/lib/format';
import { m } from '@/paraglide/messages.js';

import { type RecentEntry, recentEntries } from '../model/recent';
import { useLibraryState } from '../store';
import { PlayArt } from './play-art';

const CARDS = 'grid grid-cols-[repeat(5,minmax(0,10rem))] gap-3';
const SKELETON_KEYS = Array.from({ length: 5 }, (_, index) => `card-${index}`);

export function LibraryRecent({
  instances,
  selected,
}: {
  instances: Instance[];
  selected: Instance | undefined;
}) {
  const plays = useLatestPlays(instances.length);
  const statuses = useInstanceStatuses();

  return (
    <section className="flex shrink-0 flex-col gap-2.5 p-4">
      <h2 className="text-sm font-semibold">{m['app.library.recent']()}</h2>
      <QueryState
        query={plays}
        pending={
          <div className={CARDS}>
            {SKELETON_KEYS.map((key) => (
              <Skeleton key={key} className="aspect-[5/7]" />
            ))}
          </div>
        }
      >
        {(data) => {
          const entries = recentEntries(instances, data, selected?.id);
          if (entries.length === 0) {
            return (
              <p className="text-xs text-muted-foreground">
                {m['app.library.recent_empty']()}
              </p>
            );
          }
          return (
            <div className={CARDS}>
              {entries.map((entry) => (
                <RecentCard
                  key={entry.instance.id}
                  entry={entry}
                  status={statuses[entry.instance.id]}
                />
              ))}
            </div>
          );
        }}
      </QueryState>
    </section>
  );
}

function RecentCard({
  entry,
  status,
}: {
  entry: RecentEntry;
  status: InstanceStatus | undefined;
}) {
  const { instance, play, fresh } = entry;
  const launch = useLaunchInstance();
  const navigate = useNavigate();
  const { select } = useLibraryState();
  const loader = useLoaderName(instance.loader);
  const busy = isBusy(status);
  const name = play ? play.name || instance.name : instance.name;
  const KindIcon = play && targetIcon(play.target);
  const start = () => {
    if (busy) return;
    launch.mutate({ id: instance.id, quickPlay: play?.target });
  };

  return (
    <ContextMenu>
      <ContextMenuTrigger
        render={
          <div
            data-active={busy || undefined}
            className="group relative min-w-0 border border-border bg-card text-xs transition-colors hover:border-ember has-[button:focus-visible]:border-ring has-[button:focus-visible]:ring-1 has-[button:focus-visible]:ring-ring data-active:border-ember"
          />
        }
      >
        <button
          type="button"
          aria-disabled={busy || undefined}
          aria-label={
            play
              ? m['app.library.play_in']({ name, instance: instance.name })
              : m['app.library.play']({ name })
          }
          onClick={start}
          className="block w-full pb-2 text-left outline-none aria-disabled:cursor-default"
        >
          <span className="relative mb-2 block aspect-square overflow-hidden bg-muted">
            {play ? (
              <PlayArt play={play} instance={instance} />
            ) : (
              <InstanceIcon
                instance={instance}
                size="full"
                className="ring-0"
              />
            )}
            {!busy && (
              <span className="absolute inset-0 grid place-items-center bg-background/60 opacity-0 transition-opacity group-hover:opacity-100 group-has-[button:focus-visible]:opacity-100">
                <PlayIcon weight="fill" className="size-8 text-ember" />
              </span>
            )}
            {fresh && (
              <span className="absolute top-1.5 left-1.5 bg-ember px-1.5 py-0.5 text-[10px] font-bold text-ember-foreground">
                {m['app.library.new']()}
              </span>
            )}
            {KindIcon && (
              <span className="absolute right-0 bottom-0 grid size-5 place-items-center bg-card text-muted-foreground">
                <KindIcon className="size-3" />
              </span>
            )}
          </span>
          <span className="block truncate px-2 font-semibold">{name}</span>
          {play ? (
            <span className="block truncate px-2 text-[11px] text-muted-foreground">
              {instance.name}
            </span>
          ) : (
            <span className="block truncate px-2 font-mono text-[11px] text-muted-foreground">
              {`${loader} · ${instance.gameVersion}`}
            </span>
          )}
          <span className="block truncate px-2 text-[11px] text-muted-foreground">
            {detail(entry, status)}
          </span>
        </button>
        <span className="pointer-events-none absolute inset-x-0 top-0 aspect-square">
          <LaunchBar
            status={status}
            className="absolute inset-x-0 bottom-0 h-6 text-[10px]"
          />
        </span>
      </ContextMenuTrigger>
      <ContextMenuContent className="w-48">
        <ActionItems
          actions={[
            {
              id: 'play',
              label: m['app.instances.action.play'](),
              icon: PlayIcon,
              onSelect: start,
              disabled: busy,
            },
            {
              id: 'select',
              label: m['app.library.select'](),
              icon: CursorClickIcon,
              onSelect: () => select(instance.id),
            },
            {
              id: 'open',
              label: m['app.library.open_instance'](),
              icon: ArrowSquareOutIcon,
              onSelect: () =>
                navigate({
                  to: '/instances/$instanceId',
                  params: { instanceId: instance.id },
                }),
            },
          ]}
          item={ContextMenuItem}
          separator={ContextMenuSeparator}
        />
      </ContextMenuContent>
    </ContextMenu>
  );
}

function detail(
  { time, fresh }: RecentEntry,
  status: InstanceStatus | undefined,
) {
  if (isPreparing(status)) return stageLabel(status);
  if (status?.state === 'running') return m['app.instances.status.running']();
  if (fresh) return m['app.instances.never_played']();
  return formatRelative(time);
}
