import { client } from '../core/transport';
import type {
  GameVersion,
  IconChoice,
  Instance,
  InstanceIcon,
  InstanceUpdate,
  LoaderInfo,
  LoaderKind,
  LoaderVersion,
  NewInstance,
} from '../generated/desktop';

export type {
  GameVersion,
  IconChoice,
  Instance,
  InstanceIcon,
  InstanceUpdate,
  LoaderInfo,
  LoaderKind,
  LoaderVersion,
  NewInstance,
  Resolution,
  VersionKind,
} from '../generated/desktop';

export type GeneratedIcon = Extract<InstanceIcon, { kind: 'generated' }>;

export const instanceApi = {
  gameVersions: (loader: LoaderKind) =>
    client.call<GameVersion[]>('instance', 'game_versions', { loader }),
  loaders: () => client.call<LoaderInfo[]>('instance', 'loaders'),
  loaderVersions: (loader: LoaderKind, game: string) =>
    client.call<LoaderVersion[]>('instance', 'loader_versions', {
      loader,
      game,
    }),
  list: () => client.call<Instance[]>('instance', 'list'),
  get: (id: string) => client.call<Instance>('instance', 'get', { id }),
  create: (instance: NewInstance) =>
    client.call<Instance>('instance', 'create', { instance }),
  update: (id: string, update: InstanceUpdate) =>
    client.call<Instance>('instance', 'update_instance', { id, update }),
  setIcon: (id: string, icon: IconChoice | null) =>
    client.call<Instance>('instance', 'set_icon', { id, icon }),
  readIcon: (path: string) =>
    client.call<string>('instance', 'read_icon', { path }),
  iconImage: (id: string) =>
    client.call<string | null>('instance', 'icon_image', { id }),
  duplicate: (id: string, name: string) =>
    client.call<Instance>('instance', 'duplicate', { id, name }),
  remove: (id: string) => client.call<void>('instance', 'remove', { id }),
  install: (id: string) =>
    client.call<void>('instance', 'install_instance', { id }),
  repair: (id: string) => client.call<void>('instance', 'repair', { id }),
  openFolder: (id: string) =>
    client.call<void>('instance', 'open_folder', { id }),
};
