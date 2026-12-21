import {
  GlobeHemisphereWestIcon,
  HardDrivesIcon,
  type Icon,
} from '@phosphor-icons/react';

import type { QuickPlay, RecentPlay } from '@/api/instance';

export function sameTarget(a: QuickPlay, b: QuickPlay): boolean {
  if (a.kind === 'world') return b.kind === 'world' && a.name === b.name;
  return b.kind === 'server' && a.address === b.address;
}

export function targetKey(target: QuickPlay): string {
  return `${target.kind}:${targetName(target)}`;
}

export function targetIcon(target: QuickPlay): Icon {
  return target.kind === 'world' ? GlobeHemisphereWestIcon : HardDrivesIcon;
}

export function playLabel({ name, target }: RecentPlay): string {
  return name || targetName(target);
}

function targetName(target: QuickPlay): string {
  return target.kind === 'world' ? target.name : target.address;
}
