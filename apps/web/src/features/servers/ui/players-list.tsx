import { CrownSimpleIcon, LockSimpleIcon } from '@phosphor-icons/react';
import { cn } from 'cn';
import { useMemo } from 'react';

import type { Player, Server } from '@/api/server';
import { ActionContextMenu } from '@/components/action-context-menu';
import {
  type ListRowProps,
  SectionedList,
} from '@/components/list/sectioned-list';
import { AccountAvatar } from '@/features/auth';
import { useMinuteTick } from '@/hooks/use-minute-tick';
import { formatProgress } from '@/lib/format';
import { NO_SELECTION, selectOnly } from '@/lib/selection';
import { m } from '@/paraglide/messages.js';

import {
  lacksAccess,
  type PlayerSection,
  presenceLabel,
  presenceTime,
} from '../model/players';
import { usePlayerActions } from './players-actions';

const FACE = 28;

const nameOf = ({ name }: Player) => name;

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
  onSelect: (name: string | null) => void;
}) {
  useMinuteTick();
  const list = useMemo(
    () =>
      sections.map(({ presence, players }) => ({
        id: presence,
        label: presenceLabel[presence](),
        count:
          presence === 'online' && max !== null
            ? formatProgress(players.length, max, 'count')
            : players.length,
        items: players,
      })),
    [sections, max],
  );

  return (
    <SectionedList
      label={m['app.servers.tabs.players']()}
      sections={list}
      keyOf={nameOf}
      selection={selected ? selectOnly(selected.name) : NO_SELECTION}
      onSelect={({ active }) => onSelect(active)}
      renderRow={(player, row) => (
        <PlayerRow
          server={server}
          player={player}
          locked={whitelist && !player.ban && lacksAccess(player)}
          row={row}
        />
      )}
    />
  );
}

function PlayerRow({
  server,
  player,
  locked,
  row,
}: {
  server: Server;
  player: Player;
  locked: boolean;
  row: ListRowProps;
}) {
  const { allow, op, kick, ban, pardon } = usePlayerActions(server, player);
  const dimmed = !player.onlineSince && 'opacity-60';

  return (
    <ActionContextMenu
      actions={
        player.ban
          ? [pardon]
          : [allow, op, ...(player.onlineSince ? [kick] : []), ban]
      }
    >
      <div {...row} className={cn(row.className, 'flex items-center gap-2.5')}>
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
      </div>
    </ActionContextMenu>
  );
}

export function OperatorMark() {
  return (
    <span title={m['app.servers.players.operator']()}>
      <CrownSimpleIcon className="size-3.5 text-ember" />
    </span>
  );
}
