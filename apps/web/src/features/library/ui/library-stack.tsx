import { cn } from 'cn';

import type { Instance, InstanceStatus } from '@/api/instance';
import { Button } from '@/components/ui/button';
import {
  Tooltip,
  TooltipContent,
  TooltipTrigger,
} from '@/components/ui/tooltip';
import { isBusy, useLaunchInstance } from '@/features/instances';
import { formatRelative } from '@/lib/format';
import { m } from '@/paraglide/messages.js';

import { playKey } from '../model/play';
import { useRecentPlays } from '../queries/library';
import { PlayArt } from './play-art';

const SLOT = 52;
const PEEK = 8;
const VISIBLE_WHEN_CLOSED = 3;

export function LibraryStack({
  instance,
  status,
}: {
  instance: Instance;
  status: InstanceStatus | undefined;
}) {
  const plays = useRecentPlays(instance.id).data ?? [];
  const launch = useLaunchInstance();
  if (plays.length === 0 || isBusy(status)) return null;

  return (
    <div className="group/stack absolute bottom-0 left-full ml-3 size-11">
      <div
        className="pointer-events-none absolute bottom-0 left-0 w-full group-hover/stack:pointer-events-auto group-focus-within/stack:pointer-events-auto"
        style={{ height: plays.length * SLOT }}
      />
      {plays.map((play, index) => (
        <Tooltip key={playKey(play)}>
          <TooltipTrigger
            render={
              <Button
                variant="outline"
                aria-label={m['app.library.play_in']({
                  name: play.name,
                  instance: instance.name,
                })}
                onClick={() =>
                  launch.mutate({ id: instance.id, quickPlay: play.target })
                }
                className={cn(
                  'absolute bottom-0 left-0 size-11 overflow-hidden border-2 border-card bg-card p-0 ring-1 ring-border transition-[translate,scale,opacity] duration-200 ease-out hover:border-ember motion-reduce:transition-none dark:border-card dark:bg-card dark:hover:bg-card',
                  'translate-y-(--closed) scale-(--shrink) group-hover/stack:translate-y-(--open) group-hover/stack:scale-100 group-hover/stack:opacity-100 group-focus-within/stack:translate-y-(--open) group-focus-within/stack:scale-100 group-focus-within/stack:opacity-100',
                  index >= VISIBLE_WHEN_CLOSED && 'opacity-0',
                )}
                style={
                  {
                    zIndex: plays.length - index,
                    '--closed': `${-index * PEEK}px`,
                    '--open': `${-index * SLOT}px`,
                    '--shrink': 1 - index * 0.06,
                  } as React.CSSProperties
                }
              />
            }
          >
            <PlayArt play={play} instance={instance} />
          </TooltipTrigger>
          <TooltipContent side="right" className="grid gap-0.5">
            <span className="font-semibold">{play.name}</span>
            <span>
              {play.target.kind === 'world'
                ? m['app.library.world']()
                : m['app.library.server']()}
              {' · '}
              {formatRelative(play.lastPlayed)}
            </span>
          </TooltipContent>
        </Tooltip>
      ))}
    </div>
  );
}
