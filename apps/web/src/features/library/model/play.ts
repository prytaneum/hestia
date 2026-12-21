import type { RecentPlay } from '@/api/instance';

export function playKey({ instanceId, target }: RecentPlay): string {
  const id = target.kind === 'world' ? target.name : target.address;
  return `${instanceId}:${target.kind}:${id}`;
}
