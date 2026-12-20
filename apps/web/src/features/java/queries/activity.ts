import { m } from '@/paraglide/messages.js';

import { majorLabel, vendorLabel } from '../model/labels';
import { useFindRelease } from './catalog';
import { useJavaInstalls } from './installs';

export function useJavaActivity() {
  const installs = useJavaInstalls();
  const findRelease = useFindRelease();

  return Object.entries(installs).flatMap(([id, status]) => {
    if (status.state !== 'running') return [];
    const release = findRelease(id);
    return [
      {
        id: `java:${id}`,
        title: release
          ? majorLabel(release.major)
          : m['app.settings.java.pending_title'](),
        detail: release
          ? `${vendorLabel[release.vendor]()} ${release.version}`
          : undefined,
        done: status.done,
        total: status.total,
      },
    ];
  });
}
