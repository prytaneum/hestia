import { request } from '../daemon';
import type { ServerRef } from './server';

export type {
  LogFile as ServerLogFile,
  MarkedLine,
} from '../generated/daemon';

export const serverLogApi = {
  files: ({ remote, id }: ServerRef) =>
    request(remote, 'GET /v1/servers/{server}/logs/files', { server: id }),
  read: ({ remote, id }: ServerRef, path: string) =>
    request(remote, 'GET /v1/servers/{server}/logs/files/content', {
      server: id,
      path,
    }),
};
