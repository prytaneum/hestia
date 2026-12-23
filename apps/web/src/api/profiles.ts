import { client } from './core/transport';
import type { PlayerLook, PlayerProfile } from './generated/desktop';

export type { PlayerLook, PlayerProfile } from './generated/desktop';

export const profilesApi = {
  find: (name: string) =>
    client.call<PlayerProfile | null>('skins', 'find_player', { name }),
  look: (uuid: string) =>
    client.call<PlayerLook | null>('skins', 'player_look', { uuid }),
};
