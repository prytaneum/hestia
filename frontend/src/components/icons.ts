import type { Icon } from '@phosphor-icons/react';
import {
  CubeIcon,
  DatabaseIcon,
  HardDrivesIcon,
  ImagesIcon,
  PackageIcon,
  PlugIcon,
  PuzzlePieceIcon,
  SparkleIcon,
} from '@phosphor-icons/react';

import type { ContentKind } from '@/api';
import { m } from '@/paraglide/messages.js';

export function entryIcon(kind: 'instance' | 'server'): Icon {
  return kind === 'server' ? HardDrivesIcon : CubeIcon;
}

export function contentIcon(kind: ContentKind): Icon {
  switch (kind) {
    case 'mod':
      return PuzzlePieceIcon;
    case 'resource_pack':
      return ImagesIcon;
    case 'shader':
      return SparkleIcon;
    case 'data_pack':
      return DatabaseIcon;
    case 'modpack':
      return PackageIcon;
    case 'plugin':
      return PlugIcon;
    case 'behavior_pack':
      return PackageIcon;
  }
}

export const contentKindLabel: Record<ContentKind, () => string> = {
  mod: m['domain.kind.mod'],
  resource_pack: m['domain.kind.resourcepack'],
  shader: m['domain.kind.shader'],
  data_pack: m['domain.kind.datapack'],
  modpack: m['domain.kind.modpack'],
  plugin: m['domain.kind.plugin'],
  behavior_pack: m['domain.kind.behaviorpack'],
};
