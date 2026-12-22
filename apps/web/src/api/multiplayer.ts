import { members } from './core/members';
import { client, type Unlisten } from './core/transport';
import type {
  JoinedEvent,
  NewServer,
  ResourcePackPolicy,
  SavedServer,
} from './generated/desktop';

export type {
  JoinedEvent,
  NewServer,
  ResourcePackPolicy,
  SavedServer,
} from './generated/desktop';

export const RESOURCE_PACK_POLICIES = members<ResourcePackPolicy>({
  prompt: true,
  enabled: true,
  disabled: true,
});

const JOINED_EVENT = 'multiplayer:joined';

export const multiplayerApi = {
  servers: (instanceId: string) =>
    client.call<SavedServer[]>('multiplayer', 'saved_servers', {
      instanceId,
    }),
  add: (instanceId: string, server: NewServer) =>
    client.call<void>('multiplayer', 'add_server', { instanceId, server }),
  update: (instanceId: string, address: string, server: NewServer) =>
    client.call<void>('multiplayer', 'update_server', {
      instanceId,
      address,
      server,
    }),
  remove: (instanceId: string, address: string) =>
    client.call<void>('multiplayer', 'remove_server', {
      instanceId,
      address,
    }),
  onJoined: (handler: (event: JoinedEvent) => void): Promise<Unlisten> =>
    client.listen<JoinedEvent>(JOINED_EVENT, handler),
};
