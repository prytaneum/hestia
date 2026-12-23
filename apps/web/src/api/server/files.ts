import { client } from '../core/transport';
import { request } from '../daemon';
import type { ServerRef } from './server';

export type { FileEntry } from '../generated/daemon';

export interface RemoteFile {
  path: string;
  directory: boolean;
}

export const serverFilesApi = {
  list: ({ remote, id }: ServerRef, path: string) =>
    request(remote, 'GET /v1/servers/{server}/files', { server: id, path }),
  createFolder: ({ remote, id }: ServerRef, path: string) =>
    request(remote, 'POST /v1/servers/{server}/files', { server: id, path }),
  move: ({ remote, id }: ServerRef, path: string, to: string) =>
    request(
      remote,
      'PATCH /v1/servers/{server}/files',
      { server: id, path },
      { to },
    ),
  remove: ({ remote, id }: ServerRef, path: string) =>
    request(remote, 'DELETE /v1/servers/{server}/files', { server: id, path }),
  upload: ({ remote, id }: ServerRef, folder: string, path: string) =>
    client.call<void>('server', 'upload_server_file', {
      remote,
      server: id,
      folder,
      path,
    }),
  download: ({ remote, id }: ServerRef, path: string, target: string) =>
    client.call<void>('server', 'download_server_file', {
      remote,
      server: id,
      path,
      target,
    }),
  downloadAll: (
    { remote, id }: ServerRef,
    files: RemoteFile[],
    folder: string,
  ) =>
    client.call<void>('server', 'download_server_files', {
      remote,
      server: id,
      files,
      folder,
    }),
  read: ({ remote, id }: ServerRef, path: string) =>
    client.call<ArrayBuffer>('server', 'read_server_file', {
      remote,
      server: id,
      path,
    }),
  write: ({ remote, id }: ServerRef, path: string, text: string) =>
    client.call<void>('server', 'write_server_file', {
      remote,
      server: id,
      path,
      text,
    }),
};
