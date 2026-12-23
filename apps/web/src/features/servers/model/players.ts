import type {
  Ban,
  Player,
  PlayerChange,
  PlayerLocation,
  Players,
} from '@/api/server';
import { capitalize, formatHours, formatRelative } from '@/lib/format';
import { matchesQuery } from '@/lib/matches-query';
import { m } from '@/paraglide/messages.js';

export type PlayerPresence = 'online' | 'offline' | 'banned';
export type PlayerFilter = 'operator' | 'whitelisted' | 'not_whitelisted';

interface FilterOption {
  id: PlayerFilter;
  label: () => string;
  accepts: (player: Player) => boolean;
}

export interface PlayerSection {
  presence: PlayerPresence;
  players: Player[];
}

const MINUTE_MS = 60_000;
const PLAYER_NAME = /^\w{3,16}$/;
const CONSOLE_SOURCES = ['server', 'console'];
const PRESENCES: PlayerPresence[] = ['online', 'offline', 'banned'];

const dimensionLabel: Record<string, (() => string) | undefined> = {
  'minecraft:overworld': m['app.servers.players.dimension.overworld'],
  'minecraft:the_nether': m['app.servers.players.dimension.nether'],
  'minecraft:the_end': m['app.servers.players.dimension.end'],
};

export const presenceLabel: Record<PlayerPresence, () => string> = {
  online: m['app.servers.players.presence.online'],
  offline: m['app.servers.players.presence.offline'],
  banned: m['app.servers.players.presence.banned'],
};

export const playerFilters: FilterOption[] = [
  {
    id: 'operator',
    label: m['app.servers.players.operator'],
    accepts: (player) => player.operator,
  },
  {
    id: 'whitelisted',
    label: m['app.servers.players.whitelisted'],
    accepts: (player) => player.whitelisted,
  },
  {
    id: 'not_whitelisted',
    label: m['app.servers.players.not_whitelisted'],
    accepts: (player) => !player.whitelisted,
  },
];

export function presenceOf(player: Player): PlayerPresence {
  if (player.onlineSince) return 'online';
  return player.ban ? 'banned' : 'offline';
}

export function isPlayerName(name: string): boolean {
  return PLAYER_NAME.test(name);
}

export function findPlayer(
  players: Player[],
  name: string,
): Player | undefined {
  const wanted = name.toLowerCase();
  return players.find((player) => player.name.toLowerCase() === wanted);
}

export function onlineCount({ players }: Players): number {
  return players.filter((player) => player.onlineSince).length;
}

export function lacksAccess(player: Player): boolean {
  return !player.whitelisted && !player.operator;
}

export function filterPlayers(
  players: Player[],
  query: string,
  filters: PlayerFilter[],
): Player[] {
  const chosen = playerFilters.filter(({ id }) => filters.includes(id));
  return players.filter(
    (player) =>
      matchesQuery(query, player.name) &&
      (chosen.length === 0 || chosen.some(({ accepts }) => accepts(player))),
  );
}

function lastActive({ onlineSince, lastSeen }: Player): string {
  return onlineSince ?? lastSeen ?? '';
}

function byRank(a: Player, b: Player): number {
  return (
    Number(b.operator) - Number(a.operator) ||
    lastActive(b).localeCompare(lastActive(a)) ||
    a.name.localeCompare(b.name)
  );
}

export function playerSections(players: Player[]): PlayerSection[] {
  return PRESENCES.map((presence) => ({
    presence,
    players: players
      .filter((player) => presenceOf(player) === presence)
      .sort(byRank),
  })).filter((section) => section.players.length > 0);
}

export function presenceTime({ onlineSince, lastSeen }: Player): string {
  const since = onlineSince ?? lastSeen;
  if (!since) return m['app.servers.players.never_joined']();
  const elapsed = Math.max(Date.now() - Date.parse(since), 0);
  if (onlineSince) return formatHours(Math.max(elapsed, MINUTE_MS) / 1000);
  return elapsed < MINUTE_MS
    ? m['app.servers.players.just_now']()
    : formatRelative(since);
}

export function locationLabel({ dimension, x, y, z }: PlayerLocation): string {
  const name =
    dimensionLabel[dimension]?.() ??
    capitalize(dimension.replace(/^.*:/, '').replaceAll('_', ' '));
  return `${name} ${[x, y, z].map(Math.floor).join(', ')}`;
}

export function banSourceLabel({ source }: Ban): string | null {
  if (!source) return null;
  return CONSOLE_SOURCES.includes(source.toLowerCase())
    ? m['app.servers.players.ban.from_console']()
    : m['app.servers.players.ban.by']({ name: source });
}

export function changeNotice({ action }: PlayerChange, name: string): string {
  switch (action) {
    case 'op':
      return m['app.servers.players.notice.op']({ name });
    case 'deop':
      return m['app.servers.players.notice.deop']({ name });
    case 'allow':
      return m['app.servers.players.notice.allow']({ name });
    case 'disallow':
      return m['app.servers.players.notice.disallow']({ name });
    case 'ban':
      return m['app.servers.players.notice.ban']({ name });
    case 'pardon':
      return m['app.servers.players.notice.pardon']({ name });
    case 'kick':
      return m['app.servers.players.notice.kick']({ name });
  }
}
