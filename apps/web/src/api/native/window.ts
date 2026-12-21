import { isTauri } from '@tauri-apps/api/core';
import { getCurrentWindow } from '@tauri-apps/api/window';

import type { Unlisten } from '../core/transport';

export const windowApi = {
  available: isTauri(),
  isMaximized: () => getCurrentWindow().isMaximized(),
  onResized: (handler: () => void): Promise<Unlisten> =>
    getCurrentWindow().onResized(handler),
  onFocusChanged: (handler: (focused: boolean) => void): Promise<Unlisten> =>
    getCurrentWindow().onFocusChanged(({ payload }) => handler(payload)),
  minimize: () => getCurrentWindow().minimize(),
  toggleMaximize: () => getCurrentWindow().toggleMaximize(),
  close: () => getCurrentWindow().close(),
};
