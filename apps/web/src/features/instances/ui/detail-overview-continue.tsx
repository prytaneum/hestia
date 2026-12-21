import { PlayIcon } from '@phosphor-icons/react';

import type { QuickPlay, QuickPlaySupport } from '@/api/instance';
import { SideCard } from '@/components/detail/side-card';
import { Thumbnail } from '@/components/thumbnail';
import { Button } from '@/components/ui/button';
import { formatRelative } from '@/lib/format';
import { m } from '@/paraglide/messages.js';

import { playLabel, targetIcon, targetKey } from '../model/quick-play';
import { usePlayableRecents } from '../queries/recent';

const SHOWN = 3;

export function ContinueCard({
  instanceId,
  busy,
  support,
  play,
}: {
  instanceId: string;
  busy: boolean;
  support: QuickPlaySupport | undefined;
  play: (target: QuickPlay) => void;
}) {
  const plays = usePlayableRecents(instanceId, support).slice(0, SHOWN);
  if (plays.length === 0) return null;

  return (
    <SideCard title={m['app.instances.continue.title']()}>
      <div className="-my-1.5 divide-y divide-border">
        {plays.map((entry) => {
          const world = entry.target.kind === 'world';
          const time = formatRelative(entry.lastPlayed);
          return (
            <div
              key={targetKey(entry.target)}
              className="flex items-center gap-3 py-1.5"
            >
              <Thumbnail icon={targetIcon(entry.target)} src={entry.icon} />
              <div className="min-w-0 flex-1">
                <div className="truncate text-sm font-medium">
                  {playLabel(entry)}
                </div>
                <div className="truncate text-xs text-muted-foreground">
                  {world
                    ? m['app.instances.continue.world']({ time })
                    : m['app.instances.continue.server']({ time })}
                </div>
              </div>
              <Button
                variant="outline"
                size="sm"
                disabled={busy}
                onClick={() => play(entry.target)}
              >
                <PlayIcon
                  data-icon="inline-start"
                  weight="fill"
                  className="text-ember"
                />
                {m['app.instances.action.play']()}
              </Button>
            </div>
          );
        })}
      </div>
    </SideCard>
  );
}
