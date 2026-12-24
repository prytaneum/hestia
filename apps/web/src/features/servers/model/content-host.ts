import type { KeyStatus } from '@/api/content';
import type { Remote } from '@/api/daemon';
import {
  type Server,
  type ServerRef,
  type Software,
  serverContentApi,
  serverWorldApi,
} from '@/api/server';
import type { ContentHost, ContentStore } from '@/features/content';
import { remoteLabel } from '@/features/daemon';
import { m } from '@/paraglide/messages.js';

import { joinPath } from './files';
import { serverKey } from './server-key';

export function serverStore(server: ServerRef): ContentStore {
  return {
    id: serverKey(server),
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

export function lacksKey(key: KeyStatus | undefined): boolean {
  return key !== undefined && !key.builtIn && !key.custom;
}

export function missingKey(remote: Remote): string {
  return m['app.servers.content.curseforge_key']({
    remote: remoteLabel(remote),
  });
}

export function serverHost(
  server: Server,
  remote: Remote,
  software: Software | null,
  key: KeyStatus | undefined,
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
    unavailable: lacksKey(key) ? { curseforge: missingKey(remote) } : undefined,
  };
}
