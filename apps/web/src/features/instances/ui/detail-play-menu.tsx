import { CaretDownIcon } from '@phosphor-icons/react';

import type { QuickPlay, QuickPlaySupport } from '@/api/instance';
import { ActionItems } from '@/components/action-items';
import { Button } from '@/components/ui/button';
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuGroup,
  DropdownMenuItem,
  DropdownMenuLabel,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { m } from '@/paraglide/messages.js';

import { playLabel, targetIcon, targetKey } from '../model/quick-play';
import { usePlayableRecents } from '../queries/recent';

export function QuickPlayMenu({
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
  const plays = usePlayableRecents(instanceId, support);
  if (busy || plays.length === 0) return null;
  const title = m['app.instances.quick_play.title']();

  return (
    <DropdownMenu>
      <DropdownMenuTrigger
        render={
          <Button
            variant="ember"
            size="icon"
            aria-label={title}
            title={title}
            className="border-l border-ember-foreground/20"
          />
        }
      >
        <CaretDownIcon weight="bold" />
      </DropdownMenuTrigger>
      <DropdownMenuContent align="end" className="w-60">
        <DropdownMenuGroup>
          <DropdownMenuLabel>{title}</DropdownMenuLabel>
          <ActionItems
            item={DropdownMenuItem}
            separator={DropdownMenuSeparator}
            actions={plays.map((entry) => ({
              id: targetKey(entry.target),
              label: playLabel(entry),
              icon: targetIcon(entry.target),
              onSelect: () => play(entry.target),
            }))}
          />
        </DropdownMenuGroup>
      </DropdownMenuContent>
    </DropdownMenu>
  );
}
