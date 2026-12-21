import type { Instance, RecentPlay } from '@/api/instance';
import { InstanceIcon } from '@/features/instances';
import { ServerIcon } from '@/features/multiplayer';

export function PlayArt({
  play,
  instance,
}: {
  play: RecentPlay;
  instance: Instance;
}) {
  return play.target.kind === 'server' ? (
    <ServerIcon src={play.icon} className="size-full" />
  ) : (
    <InstanceIcon instance={instance} size="full" className="ring-0" />
  );
}
