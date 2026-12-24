import type { Remote } from '@/api/daemon';
import type { Server } from '@/api/server';
import { remoteHost } from '@/features/daemon';

export const GAME_PORT = 'game';

const DEFAULT_PORT = /:25565$/;

export function sameAddress(a: string, b: string): boolean {
  const [left, right] = [a, b].map((address) =>
    address.trim().toLowerCase().replace(DEFAULT_PORT, ''),
  );
  return left === right;
}

export function serverAddress(server: Server, remote: Remote): string {
  const host = remoteHost(remote);
  const port = server.ports[GAME_PORT];
  return port === undefined ? host : `${host}:${port}`;
}
