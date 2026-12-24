import {
  GlobeSimpleIcon,
  LockSimpleIcon,
  UserPlusIcon,
} from '@phosphor-icons/react';
import type { Ref } from 'react';

import type { Players, Server } from '@/api/server';
import { FilterMenu, type FilterOption } from '@/components/filter-menu';
import { SearchInput } from '@/components/search-input';
import { Button } from '@/components/ui/button';
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuRadioGroup,
  DropdownMenuRadioItem,
  DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { m } from '@/paraglide/messages.js';

import { lacksAccess, type PlayerFilter } from '../model/players';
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
  options,
  filters,
  onFilter,
}: {
  server: Server;
  players: Players | undefined;
  search: string;
  onSearch: (search: string) => void;
  searchRef: Ref<HTMLInputElement>;
  options: FilterOption<PlayerFilter>[];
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
        <FilterMenu options={options} value={filters} onChange={onFilter} />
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
