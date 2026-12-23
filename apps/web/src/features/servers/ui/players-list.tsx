import { CrownSimpleIcon, LockSimpleIcon } from '@phosphor-icons/react';
import {
  defaultRangeExtractor,
  type Range,
  useVirtualizer,
} from '@tanstack/react-virtual';
import { cn } from 'cn';
import {
  type CSSProperties,
  type KeyboardEvent,
  useCallback,
  useEffect,
  useId,
  useMemo,
  useRef,
} from 'react';

import type { Player, Server } from '@/api/server';
import { ActionItems } from '@/components/action-items';
import {
  ContextMenu,
  ContextMenuContent,
  ContextMenuItem,
  ContextMenuSeparator,
  ContextMenuTrigger,
} from '@/components/ui/context-menu';
import { AccountAvatar } from '@/features/auth';
import { useMinuteTick } from '@/hooks/use-minute-tick';
import { formatProgress } from '@/lib/format';
import { m } from '@/paraglide/messages.js';

import {
  lacksAccess,
  type PlayerPresence,
  type PlayerSection,
  presenceLabel,
  presenceTime,
} from '../model/players';
import { usePlayerActions } from './players-actions';

const ROW = 44;
const HEADER = 32;
const FACE = 28;

type ListItem =
  | { presence: PlayerPresence; count: number }
  | { player: Player };

export function PlayersList({
  server,
  sections,
  max,
  whitelist,
  selected,
  onSelect,
}: {
  server: Server;
  sections: PlayerSection[];
  max: number | null;
  whitelist: boolean;
  selected: Player | undefined;
  onSelect: (player: Player | null) => void;
}) {
  useMinuteTick();
  const id = useId();
  const listRef = useRef<HTMLDivElement>(null);
  const items = useMemo(
    () =>
      sections.flatMap(({ presence, players }): ListItem[] => [
        { presence, count: players.length },
        ...players.map((player) => ({ player })),
      ]),
    [sections],
  );
  const active = items.findIndex(
    (item) => 'player' in item && item.player.name === selected?.name,
  );
  const headerOf = ({ startIndex }: Pick<Range, 'startIndex'>) => {
    let header = Math.min(startIndex, items.length - 1);
    while (header > 0 && !('presence' in items[header])) header -= 1;
    return header;
  };
  const keyOf = useCallback(
    (index: number) => {
      const item = items[index];
      return 'presence' in item ? `group:${item.presence}` : item.player.name;
    },
    [items],
  );
  const virtualizer = useVirtualizer({
    count: items.length,
    getScrollElement: () => listRef.current,
    estimateSize: (index) => ('presence' in items[index] ? HEADER : ROW),
    getItemKey: keyOf,
    scrollPaddingStart: HEADER,
    overscan: 8,
    rangeExtractor: (range) => [
      ...new Set([headerOf(range), ...defaultRangeExtractor(range)]),
    ],
  });
  const stuck = virtualizer.range ? headerOf(virtualizer.range) : 0;

  useEffect(() => {
    if (active !== -1) virtualizer.scrollToIndex(active);
  }, [active, virtualizer]);

  const keyDown = (event: KeyboardEvent) => {
    const players = sections.flatMap((section) => section.players);
    const index = players.findIndex(({ name }) => name === selected?.name);
    const steps: Record<string, number> = {
      ArrowDown: index + 1,
      ArrowUp: index === -1 ? players.length - 1 : index - 1,
      Home: 0,
      End: players.length - 1,
    };
    if (!(event.key in steps)) return;
    event.preventDefault();
    const next = Math.min(Math.max(steps[event.key], 0), players.length - 1);
    onSelect(players[next]);
  };

  return (
    <div
      ref={listRef}
      role="listbox"
      aria-label={m['app.servers.tabs.players']()}
      aria-activedescendant={active === -1 ? undefined : `${id}-${active}`}
      tabIndex={0}
      className="group/list min-h-0 flex-1 overflow-y-auto outline-none"
      onKeyDown={keyDown}
    >
      <div
        role="presentation"
        className="relative"
        style={{ height: virtualizer.getTotalSize() }}
      >
        {virtualizer.getVirtualItems().map(({ index, key, start }) => {
          const item = items[index];
          const pinned = index === stuck;
          const style: CSSProperties = pinned
            ? { height: HEADER }
            : {
                height: 'presence' in item ? HEADER : ROW,
                transform: `translateY(${start}px)`,
              };
          if ('presence' in item) {
            const { presence, count } = item;
            return (
              <div
                key={key}
                role="presentation"
                style={style}
                className={cn(
                  'inset-x-0 top-0 flex items-center gap-2 bg-background px-2 text-[11px] font-semibold text-muted-foreground',
                  pinned ? 'sticky z-10' : 'absolute',
                )}
              >
                {presenceLabel[presence]()}
                <span className="font-medium tabular-nums">
                  {presence === 'online' && max !== null
                    ? formatProgress(count, max, 'count')
                    : count}
                </span>
              </div>
            );
          }
          return (
            <PlayerRow
              key={key}
              id={`${id}-${index}`}
              style={style}
              server={server}
              player={item.player}
              locked={whitelist && !item.player.ban && lacksAccess(item.player)}
              selected={index === active}
              onSelect={() => onSelect(index === active ? null : item.player)}
            />
          );
        })}
      </div>
    </div>
  );
}

function PlayerRow({
  id,
  style,
  server,
  player,
  locked,
  selected,
  onSelect,
}: {
  id: string;
  style: CSSProperties;
  server: Server;
  player: Player;
  locked: boolean;
  selected: boolean;
  onSelect: () => void;
}) {
  const { allow, op, kick, ban, pardon } = usePlayerActions(server, player);
  const dimmed = !player.onlineSince && 'opacity-60';

  return (
    <ContextMenu>
      <ContextMenuTrigger
        id={id}
        role="option"
        aria-selected={selected}
        style={style}
        className={cn(
          'absolute inset-x-0 top-0 flex items-center gap-2.5 px-2 text-xs',
          selected
            ? 'bg-muted shadow-[inset_2px_0_var(--ember)] group-focus-visible/list:ring-1 group-focus-visible/list:ring-ring group-focus-visible/list:ring-inset'
            : 'hover:bg-muted/45',
        )}
        onClick={onSelect}
      >
        <AccountAvatar
          uuid={player.uuid}
          name={player.name}
          size={FACE}
          className={cn(dimmed)}
        />
        <span className={cn('truncate font-medium', dimmed)}>
          {player.name}
        </span>
        {player.operator && <OperatorMark />}
        <span className="ml-auto flex shrink-0 items-center gap-1.5 text-muted-foreground">
          {locked && (
            <span title={m['app.servers.players.not_whitelisted']()}>
              <LockSimpleIcon className="size-3.5" />
            </span>
          )}
          {presenceTime(player)}
        </span>
      </ContextMenuTrigger>
      <ContextMenuContent className="w-48">
        <ActionItems
          actions={
            player.ban
              ? [pardon]
              : [allow, op, ...(player.onlineSince ? [kick] : []), ban]
          }
          item={ContextMenuItem}
          separator={ContextMenuSeparator}
        />
      </ContextMenuContent>
    </ContextMenu>
  );
}

export function OperatorMark() {
  return (
    <span title={m['app.servers.players.operator']()}>
      <CrownSimpleIcon className="size-3.5 text-ember" />
    </span>
  );
}
