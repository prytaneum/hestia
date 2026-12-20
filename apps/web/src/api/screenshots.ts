import { convertFileSrc } from '@tauri-apps/api/core';

import { client } from './client';

export interface Screenshot {
  instanceId: string;
  fileName: string;
  takenAt: string;
  size: number;
}

const SCHEME = 'screenshot';

function imageUrl({ instanceId, fileName, takenAt }: Screenshot) {
  const version = new Date(takenAt).getTime();
  return `${convertFileSrc(`${instanceId}/${fileName}`, SCHEME)}?v=${version}`;
}

const target = ({ instanceId, fileName }: Screenshot) => ({
  id: instanceId,
  fileName,
});

export const screenshotsApi = {
  list: (instanceId?: string) =>
    client.call<Screenshot[]>('plugin:instance|screenshots', {
      id: instanceId ?? null,
    }),
  remove: (screenshot: Screenshot) =>
    client.call<void>('plugin:instance|remove_screenshot', target(screenshot)),
  copy: (screenshot: Screenshot) =>
    client.call<void>('plugin:instance|copy_screenshot', target(screenshot)),
  reveal: (screenshot: Screenshot) =>
    client.call<void>('plugin:instance|reveal_screenshot', target(screenshot)),
  imageUrl,
  thumbnailUrl: (screenshot: Screenshot) => `${imageUrl(screenshot)}&thumbnail`,
};
