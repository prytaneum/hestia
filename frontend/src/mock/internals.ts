import {
  mockConvertFileSrc,
  mockIPC,
  mockWindows,
} from '@tauri-apps/api/mocks';

import { dispatch } from './router';

function platform(): 'linux' | 'macos' | 'windows' {
  const agent = navigator.userAgent;
  if (agent.includes('Windows')) return 'windows';
  if (agent.includes('Mac OS')) return 'macos';
  return 'linux';
}

export function installInternals(): void {
  mockWindows('main');
  mockConvertFileSrc(platform());
  mockIPC(
    (cmd, args) => dispatch(cmd, (args ?? {}) as Record<string, unknown>),
    { shouldMockEvents: true },
  );
}
