import type { GameVersion } from '@/api/instance';
import { matchesQuery } from '@/lib/matches-query';

export function latestRelease(
  versions: GameVersion[],
): GameVersion | undefined {
  return versions.find((version) => version.kind === 'release') ?? versions[0];
}

export function resolveVersion(
  versions: GameVersion[] | undefined,
  picked: string,
): string {
  if (!versions) return '';
  const supported = versions.some((version) => version.id === picked);
  return supported ? picked : (latestRelease(versions)?.id ?? '');
}

export function searchVersions<T extends { id: string }>(
  versions: T[],
  query: string,
): T[] {
  const wanted = query.trim().toLowerCase();
  const rank = ({ id }: T) => {
    const candidate = id.toLowerCase();
    if (candidate === wanted) return 0;
    return candidate.startsWith(wanted) ? 1 : 2;
  };
  return versions
    .filter((version) => matchesQuery(query, version.id))
    .sort((a, b) => rank(a) - rank(b));
}
