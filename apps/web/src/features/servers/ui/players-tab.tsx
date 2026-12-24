import {
  MagnifyingGlassIcon,
  UserPlusIcon,
  UsersIcon,
} from '@phosphor-icons/react';
import { useCallback, useMemo, useRef, useState } from 'react';

import type { Players, Server } from '@/api/server';
import { EmptyState } from '@/components/empty-state';
import { FilterChips, type FilterOption } from '@/components/filter-menu';
import { QueryState } from '@/components/query-state';
import { Button } from '@/components/ui/button';
import { Skeleton } from '@/components/ui/skeleton';
import { useShortcut } from '@/hooks/use-shortcut';
import { m } from '@/paraglide/messages.js';

import {
  filterPlayers,
  findPlayer,
  isPlayerName,
  type PlayerFilter,
  playerFilters,
  playerSections,
} from '../model/players';
import { isSettling } from '../model/status';
import { useServerPlayers } from '../queries/players';
import type { ServerTabProps } from '../registry';
import { playerStore } from '../store';
import { AddPlayerDialog } from './players-add-dialog';
import {
  BanPlayerDialog,
  KickPlayerDialog,
  OperatorDialog,
  WhitelistDialog,
} from './players-dialogs';
import { PlayersList } from './players-list';
import { PlayersPanel } from './players-panel';
import { PlayersToolbar } from './players-toolbar';
import { RemoteOffline } from './remote-offline';

export function ServerPlayersTab({ server, remote }: ServerTabProps) {
  const players = useServerPlayers(server);
  const [search, setSearch] = useState('');
  const [filters, setFilters] = useState<PlayerFilter[]>([]);
  const [selected, setSelected] = useState<string | null>(null);
  const closePanel = useCallback(() => setSelected(null), []);
  const searchRef = useRef<HTMLInputElement>(null);
  useShortcut(
    'Ctrl+F',
    useCallback((event) => {
      event.preventDefault();
      searchRef.current?.select();
    }, []),
  );

  if (remote.state !== 'connected') return <RemoteOffline remote={remote} />;

  const known = players.data?.players ?? [];
  const options = playerFilters.map(({ id, label }) => ({
    id,
    label: label(),
    count: filterPlayers(known, search, [id]).length,
  }));

  return (
    <>
      <div className="flex min-h-0 flex-1 flex-col gap-3">
        <PlayersToolbar
          server={server}
          players={players.data}
          search={search}
          onSearch={setSearch}
          searchRef={searchRef}
          options={options}
          filters={filters}
          onFilter={setFilters}
        />
        {server.status.state === 'running' &&
          players.data?.tracked === false && (
            <p className="text-xs text-muted-foreground">
              {m['app.servers.players.untracked']()}
            </p>
          )}
        <QueryState
          query={players}
          pending={<Skeleton className="h-40" />}
          isEmpty={(data) => data.players.length === 0}
          empty={
            <EmptyState
              className="flex-1"
              icon={<UsersIcon />}
              title={m['app.servers.players.empty_title']()}
              description={m['app.servers.players.empty_description']()}
            />
          }
        >
          {(data) => (
            <PlayersView
              server={server}
              data={data}
              search={search}
              options={options}
              filters={filters}
              onFilter={setFilters}
              selected={selected}
              onSelect={setSelected}
              onClose={closePanel}
            />
          )}
        </QueryState>
      </div>
      <AddPlayerDialog
        server={server}
        players={known}
        onAdded={(name) => {
          setSearch('');
          setFilters([]);
          setSelected(name);
        }}
      />
      <KickPlayerDialog server={server} />
      <BanPlayerDialog server={server} />
      <OperatorDialog server={server} />
      <WhitelistDialog server={server} players={known} />
    </>
  );
}

function PlayersView({
  server,
  data: { players, max, whitelist },
  search,
  options,
  filters,
  onFilter,
  selected,
  onSelect,
  onClose,
}: {
  server: Server;
  data: Players;
  search: string;
  options: FilterOption<PlayerFilter>[];
  filters: PlayerFilter[];
  onFilter: (filters: PlayerFilter[]) => void;
  selected: string | null;
  onSelect: (name: string | null) => void;
  onClose: () => void;
}) {
  const shown = useMemo(
    () => filterPlayers(players, search, filters),
    [players, search, filters],
  );
  const sections = useMemo(() => playerSections(shown), [shown]);
  const player = selected ? findPlayer(players, selected) : undefined;
  const narrowed = filters.length > 0 || search.trim() !== '';

  return (
    <>
      <FilterChips
        options={options}
        value={filters}
        onChange={onFilter}
        shown={m['app.servers.players.shown']({
          shown: shown.length,
          count: players.length,
        })}
      />
      <div className="flex min-h-0 flex-1 gap-4">
        {shown.length > 0 ? (
          <PlayersList
            server={server}
            sections={sections}
            max={narrowed ? null : max}
            whitelist={whitelist}
            selected={player}
            onSelect={onSelect}
          />
        ) : (
          <NoMatch
            server={server}
            name={search.trim()}
            known={findPlayer(players, search.trim()) !== undefined}
            filtered={filters.length > 0}
            onClear={() => onFilter([])}
          />
        )}
        {player && (
          <PlayersPanel
            server={server}
            player={player}
            whitelist={whitelist}
            onClose={onClose}
          />
        )}
      </div>
    </>
  );
}

function NoMatch({
  server,
  name,
  known,
  filtered,
  onClear,
}: {
  server: Server;
  name: string;
  known: boolean;
  filtered: boolean;
  onClear: () => void;
}) {
  const addable = isPlayerName(name) && !known;
  return (
    <EmptyState
      className="flex-1"
      icon={<MagnifyingGlassIcon />}
      title={m['app.servers.players.no_match']()}
      action={
        addable ? (
          <Button
            variant="outline"
            disabled={isSettling(server.status)}
            onClick={() => playerStore.actions.add(name)}
          >
            <UserPlusIcon data-icon="inline-start" />
            {m['app.servers.players.add_name']({ name })}
          </Button>
        ) : (
          filtered && (
            <Button variant="outline" onClick={onClear}>
              {m['app.filter.clear']()}
            </Button>
          )
        )
      }
    />
  );
}
