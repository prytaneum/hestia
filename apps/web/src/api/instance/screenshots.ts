import { client } from '../core/transport';
import type { Screenshot } from '../generated/desktop';

export type { Screenshot } from '../generated/desktop';

const SCHEME = 'screenshot';

function imageUrl({ instanceId, fileName, takenAt }: Screenshot) {
  const version = new Date(takenAt).getTime();
  return `${client.assetUrl(SCHEME, `${instanceId}/${fileName}`)}?v=${version}`;
}

const target = ({ instanceId, fileName }: Screenshot) => ({
  id: instanceId,
  fileName,
});

export const screenshotsApi = {
  list: (instanceId?: string) =>
    client.call<Screenshot[]>('instance', 'screenshots', {
      id: instanceId ?? null,
    }),
  remove: (screenshot: Screenshot) =>
    client.call<void>('instance', 'remove_screenshot', target(screenshot)),
  copy: (screenshot: Screenshot) =>
    client.call<void>('instance', 'copy_screenshot', target(screenshot)),
  reveal: (screenshot: Screenshot) =>
    client.call<void>('instance', 'reveal_screenshot', target(screenshot)),
  imageUrl,
  thumbnailUrl: (screenshot: Screenshot) => `${imageUrl(screenshot)}&thumbnail`,
};
