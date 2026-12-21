import { client } from '../core/transport';

export interface World {
  name: string;
  lastPlayed: string | null;
  icon: string | null;
}

export const worldsApi = {
  list: (instanceId: string) =>
    client.call<World[]>('content', 'worlds', { instanceId }),
  remove: (instanceId: string, world: string) =>
    client.call<void>('content', 'remove_world', { instanceId, world }),
  backup: (instanceId: string, world: string) =>
    client.call<string>('content', 'backup_world', { instanceId, world }),
};
