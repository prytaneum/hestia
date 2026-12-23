import { client, type Unlisten } from '../core/transport';
import { request, type Sourced } from '../daemon';
import type { PlayerChange, ServerChangedEvent } from '../generated/daemon';
import type { ServerRef } from './server';

export type {
  Ban,
  Location as PlayerLocation,
  Player,
  PlayerChange,
  PlayerDetails,
  Players,
} from '../generated/daemon';

export type ServerPlayersEvent = Sourced<ServerChangedEvent>;

const PLAYERS_EVENT = 'server:players';

export const serverPlayerApi = {
  list: ({ remote, id }: ServerRef) =>
    request(remote, 'GET /v1/servers/{server}/players', { server: id }),
  details: ({ remote, id }: ServerRef, player: string) =>
    request(remote, 'GET /v1/servers/{server}/players/{player}', {
      server: id,
      player,
    }),
  change: ({ remote, id }: ServerRef, player: string, change: PlayerChange) =>
    request(
      remote,
      'POST /v1/servers/{server}/players/{player}',
      { server: id, player },
      change,
    ),
  setWhitelist: ({ remote, id }: ServerRef, enabled: boolean) =>
    request(
      remote,
      'PATCH /v1/servers/{server}/whitelist',
      { server: id },
      { enabled },
    ),
  onChanged: (
    handler: (event: ServerPlayersEvent) => void,
  ): Promise<Unlisten> =>
    client.listen<ServerPlayersEvent>(PLAYERS_EVENT, handler),
};
