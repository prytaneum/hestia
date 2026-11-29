import type { GameVersion } from './types/minecraft';

export function downgradeBetween(
  versions: GameVersion[],
  from: string,
  to: string,
): boolean | null {
  const fromIndex = versions.findIndex((v) => v.id === from);
  const toIndex = versions.findIndex((v) => v.id === to);
  if (fromIndex < 0 || toIndex < 0) return null;
  return toIndex > fromIndex;
}
