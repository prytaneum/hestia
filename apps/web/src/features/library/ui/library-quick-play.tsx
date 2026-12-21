import {
  GlobeHemisphereWestIcon,
  HardDrivesIcon,
  PlayIcon,
} from '@phosphor-icons/react';

import type { Instance, InstanceStatus, RecentPlay } from '@/api/instance';
import { QueryState } from '@/components/query-state';
import { Skeleton } from '@/components/ui/skeleton';
import {
  isBusy,
  isPreparing,
  sameTarget,
  stageLabel,
  useInstanceStatuses,
  useLastTarget,
  useLaunchInstance,
} from '@/features/instances';
import { formatRelative } from '@/lib/format';
import { m } from '@/paraglide/messages.js';

import { playKey } from '../model/play';
import { useRecentPlays } from '../queries/library';
import { useLibraryState } from '../store';
import { PlayArt } from './play-art';

const CARDS = 'grid grid-cols-[repeat(5,minmax(0,10rem))] gap-3';
const SKELETON_KEYS = Array.from({ length: 5 }, (_, index) => `card-${index}`);

export function LibraryQuickPlay({ instances }: { instances: Instance[] }) {
  const recent = useRecentPlays();
  const statuses = useInstanceStatuses();

  return (
    <section className="flex shrink-0 flex-col gap-2.5 p-4">
      <h2 className="text-sm font-semibold">{m['app.library.quick_play']()}</h2>
      <QueryState
        query={recent}
        pending={
          <div className={CARDS}>
            {SKELETON_KEYS.map((key) => (
              <Skeleton key={key} className="aspect-[5/7]" />
            ))}
          </div>
        }
        empty={
          <p className="text-xs text-muted-foreground">
            {m['app.library.quick_play_empty']()}
          </p>
        }
      >
        {(plays) => (
          <div className={CARDS}>
            {plays.map((play) => {
              const instance = instances.find(
                ({ id }) => id === play.instanceId,
              );
              return (
                instance && (
                  <QuickPlayCard
                    key={playKey(play)}
                    play={play}
                    instance={instance}
                    status={statuses[instance.id]}
                  />
                )
              );
            })}
          </div>
        )}
      </QueryState>
    </section>
  );
}

function QuickPlayCard({
  play,
  instance,
  status,
}: {
  play: RecentPlay;
  instance: Instance;
  status: InstanceStatus | undefined;
}) {
  const launch = useLaunchInstance();
  const { select } = useLibraryState();
  const busy = isBusy(status);
  const last = useLastTarget(instance.id);
  const active = busy && last !== undefined && sameTarget(last, play.target);
  const KindIcon =
    play.target.kind === 'world' ? GlobeHemisphereWestIcon : HardDrivesIcon;
  const name = play.name || instance.name;

  let detail = formatRelative(play.lastPlayed);
  if (active && status) {
    detail = isPreparing(status)
      ? stageLabel(status)
      : m['app.instances.status.running']();
  }

  return (
    <button
      type="button"
      disabled={busy}
      data-active={active || undefined}
      aria-label={m['app.library.play_in']({ name, instance: instance.name })}
      onClick={() => {
        select(instance.id);
        launch.mutate({ id: instance.id, quickPlay: play.target });
      }}
      className="group min-w-0 border border-border bg-card pb-2 text-left text-xs transition-colors outline-none hover:border-ember focus-visible:border-ring focus-visible:ring-1 focus-visible:ring-ring disabled:pointer-events-none disabled:not-data-active:opacity-50 data-active:border-ember"
    >
      <span className="relative mb-2 block aspect-square overflow-hidden bg-muted">
        <PlayArt play={play} instance={instance} />
        <span className="absolute inset-0 grid place-items-center bg-background/60 opacity-0 transition-opacity group-hover:opacity-100 group-focus-visible:opacity-100">
          <PlayIcon weight="fill" className="size-8 text-ember" />
        </span>
        <span className="absolute right-0 bottom-0 grid size-5 place-items-center bg-card text-muted-foreground">
          <KindIcon className="size-3" />
        </span>
      </span>
      <span className="block truncate px-2 font-semibold">{name}</span>
      <span className="block truncate px-2 text-[11px] text-muted-foreground">
        {instance.name}
      </span>
      <span className="block truncate px-2 text-[11px] text-muted-foreground">
        {detail}
      </span>
    </button>
  );
}
