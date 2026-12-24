import {
  type Server,
  type ServerRef,
  type Software,
  serverContentApi,
  serverWorldApi,
} from '@/api/server';
import type { ContentHost, ContentStore } from '@/features/content';

import { joinPath } from './files';
import { serverKey } from './server-key';

export function serverStore(server: ServerRef): ContentStore {
  return {
    id: serverKey(server),
    catalog: server.remote,
    page: () => ({
      to: '/servers/$remote/$serverId',
      params: { remote: server.remote, serverId: server.id },
      search: { tab: 'content' },
    }),
    list: async ({ kind }) =>
      (await serverContentApi.list(server, kind)).map((file) => ({
        ...file,
        path: joinPath(file.folder, file.fileName),
      })),
    updates: ({ kind }) => serverContentApi.updates(server, kind),
    install: ({ kind }, request) =>
      serverContentApi.install(server, { ...request, kind }),
    importFile: (path) => serverContentApi.importFile(server, path),
    toggle: (_, fileName, enabled) =>
      serverContentApi.toggle(server, fileName, enabled),
    track: (_, fileName, provider) =>
      serverContentApi.track(server, fileName, provider),
    remove: (_, fileName) => serverContentApi.remove(server, fileName),
    worlds: {
      list: () => serverWorldApi.list(server),
      use: (world) => serverWorldApi.use(server, world),
      download: (world, target) =>
        serverWorldApi.download(server, world, target),
      remove: (world) => serverWorldApi.remove(server, world),
    },
  };
}

export function serverHost(
  server: Server,
  software: Software | null,
  actions: Pick<ContentHost, 'showFile' | 'onWorldChange'>,
): ContentHost {
  return {
    name: server.name,
    platform: software?.name,
    store: serverStore(server),
    target: {
      gameVersion: server.gameVersion,
      loaders: software?.loaders ?? [],
    },
    environment: 'server',
    ...actions,
  };
}
