import type { QuickPlay } from '@/api/instance';

export function sameTarget(a: QuickPlay, b: QuickPlay): boolean {
  if (a.kind === 'world') return b.kind === 'world' && a.name === b.name;
  return b.kind === 'server' && a.address === b.address;
}
