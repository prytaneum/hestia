import type { RecentPlay } from '@/api/instance';
import { targetKey } from '@/features/instances';

export function playKey({ instanceId, target }: RecentPlay): string {
  return `${instanceId}:${targetKey(target)}`;
}
