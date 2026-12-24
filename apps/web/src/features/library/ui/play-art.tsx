import type { Instance, RecentPlay } from '@/api/instance';
import { InstanceIcon } from '@/features/instances';
import { SavedServerIcon } from '@/features/multiplayer';

export function PlayArt({
  play,
  instance,
}: {
  play: RecentPlay;
  instance: Instance;
}) {
  return play.target.kind === 'server' ? (
    <SavedServerIcon src={play.icon} className="size-full" />
  ) : (
    <InstanceIcon instance={instance} size="full" className="ring-0" />
  );
}
