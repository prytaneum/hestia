import type { Instance, RecentPlay } from '@/api/instance';

const LIMIT = 10;

export interface RecentEntry {
  instance: Instance;
  play: RecentPlay | undefined;
  time: string;
  fresh: boolean;
}

export function recentEntries(
  instances: Instance[],
  plays: RecentPlay[],
  selectedId: string | undefined,
): RecentEntry[] {
  return instances
    .filter(({ id }) => id !== selectedId)
    .map((instance) => {
      const play = plays.find(({ instanceId }) => instanceId === instance.id);
      return {
        instance,
        play,
        time: play?.lastPlayed ?? instance.lastPlayedAt ?? instance.createdAt,
        fresh: !play && instance.lastPlayedAt === null,
      };
    })
    .sort((a, b) => Date.parse(b.time) - Date.parse(a.time))
    .slice(0, LIMIT);
}
