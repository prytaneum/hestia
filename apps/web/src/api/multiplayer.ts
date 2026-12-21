import { client, type Unlisten } from './client';

export const RESOURCE_PACK_POLICIES = [
  'prompt',
  'enabled',
  'disabled',
] as const;

export type ResourcePackPolicy = (typeof RESOURCE_PACK_POLICIES)[number];

export interface NewServer {
  name: string;
  address: string;
  resourcePacks: ResourcePackPolicy;
}

export interface SavedServer extends NewServer {
  icon: string | null;
  lastJoined: string | null;
}

export interface JoinedEvent {
  instanceId: string;
}

const JOINED_EVENT = 'multiplayer:joined';

export const multiplayerApi = {
  servers: (instanceId: string) =>
    client.call<SavedServer[]>('plugin:multiplayer|saved_servers', {
      instanceId,
    }),
  add: (instanceId: string, server: NewServer) =>
    client.call<void>('plugin:multiplayer|add_server', { instanceId, server }),
  update: (instanceId: string, address: string, server: NewServer) =>
    client.call<void>('plugin:multiplayer|update_server', {
      instanceId,
      address,
      server,
    }),
  remove: (instanceId: string, address: string) =>
    client.call<void>('plugin:multiplayer|remove_server', {
      instanceId,
      address,
    }),
  onJoined: (handler: (event: JoinedEvent) => void): Promise<Unlisten> =>
    client.listen<JoinedEvent>(JOINED_EVENT, handler),
};
