import { client } from '../core/transport';
import type { World } from '../generated/desktop';

export type { World } from '../generated/desktop';

export const worldsApi = {
  list: (instanceId: string) =>
    client.call<World[]>('content', 'worlds', { instanceId }),
  remove: (instanceId: string, world: string) =>
    client.call<void>('content', 'remove_world', { instanceId, world }),
  backup: (instanceId: string, world: string) =>
    client.call<string>('content', 'backup_world', { instanceId, world }),
};
