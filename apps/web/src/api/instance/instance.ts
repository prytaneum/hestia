import { client } from '../core/transport';

export type LoaderKind = string;

export interface LoaderInfo {
  id: LoaderKind;
  name: string;
  hasVersions: boolean;
}

export type VersionKind =
  | 'release'
  | 'snapshot'
  | 'old_beta'
  | 'old_alpha'
  | 'other';

export interface GameVersion {
  id: string;
  kind: VersionKind;
  released: string;
}

export interface LoaderVersion {
  id: string;
  stable: boolean;
}

export interface Resolution {
  width: number;
  height: number;
}

export interface GeneratedIcon {
  kind: 'generated';
  background: string;
  symbol: string;
}

export type InstanceIcon = GeneratedIcon | { kind: 'image'; key: string };

export type IconChoice = GeneratedIcon | { kind: 'image'; png: string };

export interface Instance {
  id: string;
  name: string;
  gameVersion: string;
  loader: LoaderKind;
  loaderVersion: string | null;
  javaRuntime: string | null;
  memoryMax: number | null;
  jvmArgs: string[] | null;
  resolution: Resolution | null;
  createdAt: string;
  lastPlayedAt: string | null;
  icon: InstanceIcon | null;
}

export interface NewInstance {
  name: string;
  gameVersion: string;
  loader: LoaderKind;
  loaderVersion: string | null;
  icon: IconChoice | null;
}

export interface InstanceUpdate extends Omit<NewInstance, 'icon'> {
  javaRuntime: string | null;
  memoryMax: number | null;
  jvmArgs: string[] | null;
  resolution: Resolution | null;
}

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
  remove: (id: string) => client.call<void>('instance', 'remove', { id }),
  install: (id: string) =>
    client.call<void>('instance', 'install_instance', { id }),
  repair: (id: string) => client.call<void>('instance', 'repair', { id }),
  openFolder: (id: string) =>
    client.call<void>('instance', 'open_folder', { id }),
};
