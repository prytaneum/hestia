import {
  DatabaseIcon,
  GlobeHemisphereWestIcon,
  type Icon,
  PackageIcon,
  PaletteIcon,
  PlugsIcon,
  PuzzlePieceIcon,
  SunIcon,
} from '@phosphor-icons/react';

import type { ContentKind, Folder, ProviderId } from '@/api/content';
import type { FileFilter } from '@/api/native/dialog';
import { m } from '@/paraglide/messages.js';

export const FILE_KINDS = ['mod', 'resource_pack', 'shader_pack'] as const;

export type FileKind = (typeof FILE_KINDS)[number];

export const kindLabel: Record<ContentKind, () => string> = {
  mod: m['app.content.kind.mod'],
  plugin: m['app.content.kind.plugin'],
  resource_pack: m['app.content.kind.resource_pack'],
  shader_pack: m['app.content.kind.shader_pack'],
  data_pack: m['app.content.kind.data_pack'],
  world: m['app.content.kind.world'],
  modpack: m['app.content.kind.modpack'],
};

export const kindSingular: Record<ContentKind, () => string> = {
  mod: m['app.content.kind_one.mod'],
  plugin: m['app.content.kind_one.plugin'],
  resource_pack: m['app.content.kind_one.resource_pack'],
  shader_pack: m['app.content.kind_one.shader_pack'],
  data_pack: m['app.content.kind_one.data_pack'],
  world: m['app.content.kind_one.world'],
  modpack: m['app.content.kind_one.modpack'],
};

export const kindIcon: Record<ContentKind, Icon> = {
  mod: PuzzlePieceIcon,
  plugin: PlugsIcon,
  resource_pack: PaletteIcon,
  shader_pack: SunIcon,
  data_pack: DatabaseIcon,
  world: GlobeHemisphereWestIcon,
  modpack: PackageIcon,
};

const providers: Partial<Record<ProviderId, () => string>> = {
  modrinth: m['app.content.provider.modrinth'],
  curseforge: m['app.content.provider.curseforge'],
};

export const providerLabel = (id: ProviderId): string =>
  providers[id]?.() ?? id;

const JAR: FileFilter[] = [{ name: 'Java archive', extensions: ['jar'] }];
const ZIP: FileFilter[] = [{ name: 'Zip', extensions: ['zip'] }];

export const kindFilters: Record<ContentKind, FileFilter[]> = {
  mod: JAR,
  plugin: JAR,
  resource_pack: ZIP,
  shader_pack: ZIP,
  data_pack: ZIP,
  world: ZIP,
  modpack: [{ name: 'Modpack', extensions: ['mrpack', 'zip'] }],
};

export function needsLoader(kind: ContentKind): boolean {
  return kind === 'mod' || kind === 'plugin';
}

export function fileKinds(supported: readonly ContentKind[]): FileKind[] {
  return FILE_KINDS.filter((kind) => supported.includes(kind));
}

export function folderKey(folder: Folder) {
  return [folder.kind, folder.world ?? null] as const;
}

export function fileKey(folder: Folder, fileName: string) {
  return `${folder.kind}:${folder.world ?? ''}:${fileName}`;
}
