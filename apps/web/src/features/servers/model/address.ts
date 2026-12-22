import type { Remote } from '@/api/daemon';
import type { Server } from '@/api/server';
import { remoteHost } from '@/features/daemon';

export const GAME_PORT = 'game';

export function serverAddress(server: Server, remote: Remote): string {
  const host = remoteHost(remote);
  const port = server.ports[GAME_PORT];
  return port === undefined ? host : `${host}:${port}`;
}
