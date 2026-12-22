import { client, type Unlisten } from '../core/transport';
import type {
  InstallRequest,
  Instance,
  Modpack,
  PackLinkFailedEvent,
  ProjectVersion,
} from '../generated/desktop';

export type {
  Blocked,
  Modpack,
  PackLinkFailedEvent,
} from '../generated/desktop';

const LINK_FAILED_EVENT = 'instance:pack-link-failed';

export const packApi = {
  install: (request: InstallRequest) =>
    client.call<Instance>('instance', 'install_pack', { request }),
  import: (path: string) =>
    client.call<Instance>('instance', 'import_pack', { path }),
  get: (id: string) => client.call<Modpack | null>('instance', 'pack', { id }),
  available: (id: string) =>
    client.call<ProjectVersion | null>('instance', 'pack_update', { id }),
  update: (id: string, versionId: string) =>
    client.call<void>('instance', 'update_pack', { id, versionId }),
  unlink: (id: string) => client.call<void>('instance', 'unlink_pack', { id }),
  onLinkFailed: (
    handler: (event: PackLinkFailedEvent) => void,
  ): Promise<Unlisten> =>
    client.listen<PackLinkFailedEvent>(LINK_FAILED_EVENT, handler),
};
