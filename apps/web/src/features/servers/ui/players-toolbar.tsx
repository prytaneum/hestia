import {
  FunnelSimpleIcon,
  GlobeSimpleIcon,
  LockSimpleIcon,
  UserPlusIcon,
  XIcon,
} from '@phosphor-icons/react';
import { cn } from 'cn';
import type { Ref } from 'react';

import type { Players, Server } from '@/api/server';
import { SearchInput } from '@/components/search-input';
import { Button } from '@/components/ui/button';
import {
  DropdownMenu,
  DropdownMenuCheckboxItem,
  DropdownMenuContent,
  DropdownMenuRadioGroup,
  DropdownMenuRadioItem,
  DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { m } from '@/paraglide/messages.js';

import {
  filterPlayers,
  lacksAccess,
  type PlayerFilter,
  playerFilters,
} from '../model/players';
import { isSettling } from '../model/status';
import { useSetWhitelist } from '../queries/players';
import { playerStore } from '../store';

const WHITELIST_ON = 'on';
const WHITELIST_OFF = 'off';

export function PlayersToolbar({
  server,
  players,
  search,
  onSearch,
  searchRef,
  filters,
  onFilter,
}: {
  server: Server;
  players: Players | undefined;
  search: string;
  onSearch: (search: string) => void;
  searchRef: Ref<HTMLInputElement>;
  filters: PlayerFilter[];
  onFilter: (filters: PlayerFilter[]) => void;
}) {
  return (
    <div className="flex items-center gap-2">
      <SearchInput
        ref={searchRef}
        className="w-64"
        placeholder={m['app.servers.players.search']()}
        value={search}
        onChange={onSearch}
      />
      {players && players.players.length > 0 && (
        <FilterMenu
          players={players}
          search={search}
          filters={filters}
          onFilter={onFilter}
        />
      )}
      <div className="ml-auto flex items-center gap-1">
        {players && <WhitelistMenu server={server} players={players} />}
        <Button
          disabled={!players || isSettling(server.status)}
          onClick={() => playerStore.actions.add()}
        >
          <UserPlusIcon data-icon="inline-start" />
          {m['app.servers.players.add']()}
        </Button>
      </div>
    </div>
  );
}

function FilterMenu({
  players,
  search,
  filters,
  onFilter,
}: {
  players: Players;
  search: string;
  filters: PlayerFilter[];
  onFilter: (filters: PlayerFilter[]) => void;
}) {
  return (
    <DropdownMenu>
      <DropdownMenuTrigger
        render={
          <Button
            variant="ghost"
            className={cn(filters.length === 0 && 'text-muted-foreground')}
          />
        }
      >
        <FunnelSimpleIcon data-icon="inline-start" />
        {m['app.servers.players.filter.label']()}
        {filters.length > 0 && (
          <span className="bg-ember px-1.5 text-[10px] font-semibold text-ember-foreground tabular-nums">
            {filters.length}
          </span>
        )}
      </DropdownMenuTrigger>
      <DropdownMenuContent className="w-48">
        {playerFilters.map(({ id, label }) => {
          const checked = filters.includes(id);
          const count = filterPlayers(players.players, search, [id]).length;
          return (
            <DropdownMenuCheckboxItem
              key={id}
              checked={checked}
              closeOnClick={false}
              className={cn(count === 0 && !checked && 'text-muted-foreground')}
              onCheckedChange={(next) =>
                onFilter(
                  next
                    ? [...filters, id]
                    : filters.filter((other) => other !== id),
                )
              }
            >
              {label()}
              <span className="ml-auto text-muted-foreground tabular-nums">
                {count}
              </span>
            </DropdownMenuCheckboxItem>
          );
        })}
      </DropdownMenuContent>
    </DropdownMenu>
  );
}

function WhitelistMenu({
  server,
  players: { whitelist, players },
}: {
  server: Server;
  players: Players;
}) {
  const change = useSetWhitelist(server);
  const exposed = players.some(
    (player) => player.onlineSince && lacksAccess(player),
  );

  const choose = (enabled: boolean) => {
    if (enabled === whitelist) return;
    if (enabled && exposed) playerStore.actions.turnOnWhitelist();
    else change.mutate({ enabled });
  };

  return (
    <DropdownMenu>
      <DropdownMenuTrigger
        disabled={change.isPending || isSettling(server.status)}
        render={<Button variant="ghost" className="text-muted-foreground" />}
      >
        {whitelist ? (
          <LockSimpleIcon data-icon="inline-start" />
        ) : (
          <GlobeSimpleIcon data-icon="inline-start" />
        )}
        {whitelist
          ? m['app.servers.players.whitelist.on']()
          : m['app.servers.players.whitelist.off']()}
      </DropdownMenuTrigger>
      <DropdownMenuContent align="end" className="w-64">
        <DropdownMenuRadioGroup
          value={whitelist ? WHITELIST_ON : WHITELIST_OFF}
          onValueChange={(next: string) => choose(next === WHITELIST_ON)}
        >
          <DropdownMenuRadioItem
            value={WHITELIST_OFF}
            closeOnClick
            className="items-start"
          >
            <GlobeSimpleIcon />
            <WhitelistChoice
              title={m['app.servers.players.whitelist.off']()}
              hint={m['app.servers.players.whitelist.off_hint']()}
            />
          </DropdownMenuRadioItem>
          <DropdownMenuRadioItem
            value={WHITELIST_ON}
            closeOnClick
            className="items-start"
          >
            <LockSimpleIcon />
            <WhitelistChoice
              title={m['app.servers.players.whitelist.on']()}
              hint={m['app.servers.players.whitelist.on_hint']()}
            />
          </DropdownMenuRadioItem>
        </DropdownMenuRadioGroup>
      </DropdownMenuContent>
    </DropdownMenu>
  );
}

function WhitelistChoice({ title, hint }: { title: string; hint: string }) {
  return (
    <span className="flex flex-col gap-0.5">
      <span className="font-medium">{title}</span>
      <span className="text-muted-foreground">{hint}</span>
    </span>
  );
}

export function PlayersFilterChips({
  filters,
  onFilter,
  shown,
  count,
}: {
  filters: PlayerFilter[];
  onFilter: (filters: PlayerFilter[]) => void;
  shown: number;
  count: number;
}) {
  if (filters.length === 0) return null;
  return (
    <div className="flex flex-wrap items-center gap-1.5">
      {playerFilters
        .filter(({ id }) => filters.includes(id))
        .map(({ id, label }) => (
          <Button
            key={id}
            variant="secondary"
            size="xs"
            aria-label={m['app.servers.players.filter.remove']({
              name: label(),
            })}
            onClick={() => onFilter(filters.filter((other) => other !== id))}
          >
            {label()}
            <XIcon data-icon="inline-end" className="text-muted-foreground" />
          </Button>
        ))}
      <Button
        variant="link"
        size="xs"
        className="text-muted-foreground"
        onClick={() => onFilter([])}
      >
        {m['app.servers.players.filter.clear_all']()}
      </Button>
      <span className="ml-auto text-xs text-muted-foreground tabular-nums">
        {m['app.servers.players.filter.shown']({ shown, count })}
      </span>
    </div>
  );
}
