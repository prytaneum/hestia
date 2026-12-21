import { getCurrentWebviewWindow } from '@tauri-apps/api/webviewWindow';

import type { Unlisten } from '../core/transport';

export interface DropPoint {
  x: number;
  y: number;
}

export type FileDropEvent =
  | { type: 'enter'; paths: string[]; point: DropPoint }
  | { type: 'over'; point: DropPoint }
  | { type: 'drop'; paths: string[]; point: DropPoint }
  | { type: 'leave' };

const REPORTS_PHYSICAL_PIXELS = navigator.userAgent.includes('Windows');

function toCssPixels({ x, y }: DropPoint): DropPoint {
  const scale = REPORTS_PHYSICAL_PIXELS ? window.devicePixelRatio || 1 : 1;
  return { x: x / scale, y: y / scale };
}

export const fileDropApi = {
  listen: (handler: (event: FileDropEvent) => void): Promise<Unlisten> =>
    getCurrentWebviewWindow().onDragDropEvent(({ payload }) => {
      switch (payload.type) {
        case 'leave':
          handler({ type: 'leave' });
          return;
        case 'over':
          handler({ type: 'over', point: toCssPixels(payload.position) });
          return;
        default:
          handler({
            type: payload.type,
            paths: payload.paths,
            point: toCssPixels(payload.position),
          });
      }
    }),
};
