import type { Property } from '@/api/server';
import type { Option } from '@/components/option-select';
import { m } from '@/paraglide/messages.js';

export const PROPERTY_GROUPS = [
  'players',
  'game',
  'world',
  'listing',
  'remote',
  'other',
] as const;

export type PropertyGroup = (typeof PROPERTY_GROUPS)[number];

export type PropertyControl =
  | { type: 'toggle' }
  | { type: 'number' }
  | { type: 'text' }
  | { type: 'select'; options: () => Option<string>[] };

export interface PropertyField {
  key: string;
  group: PropertyGroup;
  label: string;
  control: PropertyControl;
  value: string;
}

interface Definition {
  group: PropertyGroup;
  label: () => string;
  control: PropertyControl;
}

const toggle: PropertyControl = { type: 'toggle' };
const number: PropertyControl = { type: 'number' };
const text: PropertyControl = { type: 'text' };

const difficulty: PropertyControl = {
  type: 'select',
  options: () => [
    {
      value: 'peaceful',
      label: m['app.servers.property.difficulty.peaceful'](),
    },
    { value: 'easy', label: m['app.servers.property.difficulty.easy']() },
    { value: 'normal', label: m['app.servers.property.difficulty.normal']() },
    { value: 'hard', label: m['app.servers.property.difficulty.hard']() },
  ],
};

const gamemode: PropertyControl = {
  type: 'select',
  options: () => [
    { value: 'survival', label: m['app.servers.property.gamemode.survival']() },
    { value: 'creative', label: m['app.servers.property.gamemode.creative']() },
    {
      value: 'adventure',
      label: m['app.servers.property.gamemode.adventure'](),
    },
    {
      value: 'spectator',
      label: m['app.servers.property.gamemode.spectator'](),
    },
  ],
};

const define = (
  group: PropertyGroup,
  label: () => string,
  control: PropertyControl,
): Definition => ({ group, label, control });

const DEFINITIONS: Record<string, Definition | undefined> = {
  'max-players': define(
    'players',
    m['app.servers.property.max_players'],
    number,
  ),
  'white-list': define('players', m['app.servers.property.white_list'], toggle),
  'online-mode': define(
    'players',
    m['app.servers.property.online_mode'],
    toggle,
  ),
  'player-idle-timeout': define(
    'players',
    m['app.servers.property.player_idle_timeout'],
    number,
  ),
  difficulty: define(
    'game',
    m['app.servers.property.difficulty.label'],
    difficulty,
  ),
  gamemode: define('game', m['app.servers.property.gamemode.label'], gamemode),
  'force-gamemode': define(
    'game',
    m['app.servers.property.force_gamemode'],
    toggle,
  ),
  hardcore: define('game', m['app.servers.property.hardcore'], toggle),
  pvp: define('game', m['app.servers.property.pvp'], toggle),
  'allow-flight': define(
    'game',
    m['app.servers.property.allow_flight'],
    toggle,
  ),
  'enable-command-block': define(
    'game',
    m['app.servers.property.enable_command_block'],
    toggle,
  ),
  'spawn-protection': define(
    'game',
    m['app.servers.property.spawn_protection'],
    number,
  ),
  'level-name': define('world', m['app.servers.property.level_name'], text),
  'level-seed': define('world', m['app.servers.property.level_seed'], text),
  'generate-structures': define(
    'world',
    m['app.servers.property.generate_structures'],
    toggle,
  ),
  'allow-nether': define(
    'world',
    m['app.servers.property.allow_nether'],
    toggle,
  ),
  'view-distance': define(
    'world',
    m['app.servers.property.view_distance'],
    number,
  ),
  'simulation-distance': define(
    'world',
    m['app.servers.property.simulation_distance'],
    number,
  ),
  motd: define('listing', m['app.servers.property.motd'], text),
  'enable-status': define(
    'listing',
    m['app.servers.property.enable_status'],
    toggle,
  ),
  'hide-online-players': define(
    'listing',
    m['app.servers.property.hide_online_players'],
    toggle,
  ),
  'resource-pack': define(
    'listing',
    m['app.servers.property.resource_pack'],
    text,
  ),
  'require-resource-pack': define(
    'listing',
    m['app.servers.property.require_resource_pack'],
    toggle,
  ),
  'enable-query': define(
    'remote',
    m['app.servers.property.enable_query'],
    toggle,
  ),
  'enable-rcon': define(
    'remote',
    m['app.servers.property.enable_rcon'],
    toggle,
  ),
  'rcon.password': define(
    'remote',
    m['app.servers.property.rcon_password'],
    text,
  ),
};

export const groupLabel: Record<PropertyGroup, () => string> = {
  players: m['app.servers.property.group.players'],
  game: m['app.servers.property.group.game'],
  world: m['app.servers.property.group.world'],
  listing: m['app.servers.property.group.listing'],
  remote: m['app.servers.property.group.remote'],
  other: m['app.servers.property.group.other'],
};

const isFlag = (value: string) => value === 'true' || value === 'false';

export function propertyFields(properties: Property[]): PropertyField[] {
  const known = Object.keys(DEFINITIONS);
  const rank = ({ key }: Property) => {
    const index = known.indexOf(key);
    return index < 0 ? known.length : index;
  };

  return properties
    .filter(({ managed }) => !managed)
    .sort((a, b) => rank(a) - rank(b) || a.key.localeCompare(b.key))
    .map(({ key, value }) => {
      const definition = DEFINITIONS[key];
      return {
        key,
        group: definition?.group ?? 'other',
        label: definition?.label() ?? key,
        control: definition?.control ?? (isFlag(value) ? toggle : text),
        value,
      };
    });
}
