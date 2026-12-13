import { listen, type UnlistenFn } from '@tauri-apps/api/event';

import type { AppError } from '@/lib/errors';

import { client } from './client';

export type StorageSource = 'env' | 'pointer' | 'default';
export type RelocateMode = 'switch' | 'move';

export interface Relocation {
  from: string;
  to: string;
}

export interface Scheduled {
  to: string;
  mode: RelocateMode;
}

export interface StorageInfo {
  home: string;
  source: StorageSource;
  defaultHome: string;
  relocation: Relocation | null;
  scheduled: Scheduled | null;
}

export type MoveStatus =
  | { state: 'running'; done: number; total: number }
  | { state: 'failed'; error: AppError };

const MOVE_PROGRESS_EVENT = 'storage:move-progress';

export const storageApi = {
  info: () => client.call<StorageInfo>('plugin:storage|info'),
  size: () => client.call<number>('plugin:storage|size'),
  relocate: (path: string, mode: RelocateMode) =>
    client.call<void>('plugin:storage|relocate', { path, mode }),
  reset: (mode: RelocateMode) =>
    client.call<void>('plugin:storage|reset', { mode }),
  moveStatus: () =>
    client.call<MoveStatus | null>('plugin:storage|move_status'),
  open: () => client.call<void>('plugin:storage|open'),
  restart: () => client.call<void>('plugin:storage|restart'),
  onMoveProgress: (
    handler: (status: MoveStatus) => void,
  ): Promise<UnlistenFn> =>
    listen<MoveStatus>(MOVE_PROGRESS_EVENT, (event) => handler(event.payload)),
};
