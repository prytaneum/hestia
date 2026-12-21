import type { Instance } from '@/api/instance';
import { type Screenshot, screenshotsApi } from '@/api/screenshots';
import { LaunchBar, useInstanceStatuses } from '@/features/instances';
import { useScreenshots } from '@/features/screenshots';

import { useLauncherArt } from '../queries/library';
import { useLibraryState } from '../store';

export function LibraryHero({ instance }: { instance: Instance | undefined }) {
  const { launcherArt } = useLibraryState();
  const art = useLauncherArt(launcherArt, instance?.gameVersion);
  const status = useInstanceStatuses()[instance?.id ?? ''];
  const missing = !launcherArt || (!art.isPending && !art.data);

  return (
    <div className="relative max-h-[65vh] min-h-56 flex-1 overflow-hidden bg-muted">
      {launcherArt && art.data && <HeroImage key={art.data} src={art.data} />}
      {missing && instance && <ScreenshotHero instanceId={instance.id} />}
      <LaunchBar status={status} className="absolute inset-x-0 bottom-0" />
    </div>
  );
}

function ScreenshotHero({ instanceId }: { instanceId: string }) {
  const newest = useScreenshots(instanceId).data?.reduce<
    Screenshot | undefined
  >(
    (latest, next) =>
      latest && latest.takenAt >= next.takenAt ? latest : next,
    undefined,
  );
  return newest ? <HeroImage src={screenshotsApi.imageUrl(newest)} /> : null;
}

function HeroImage({ src }: { src: string }) {
  return (
    <img
      src={src}
      alt=""
      draggable={false}
      className="absolute inset-0 size-full animate-in object-cover duration-300 fade-in-0 motion-reduce:animate-none"
    />
  );
}
