import type { AppError } from './core/error';
import { client, type Unlisten } from './core/transport';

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
  | { state: 'failed'; error: AppError }
  | { state: 'moved'; error: AppError };

const MOVE_PROGRESS_EVENT = 'storage:move-progress';

export const storageApi = {
  info: () => client.call<StorageInfo>('storage', 'info'),
  size: () => client.call<number>('storage', 'size'),
  relocate: (path: string, mode: RelocateMode) =>
    client.call<void>('storage', 'relocate', { path, mode }),
  reset: (mode: RelocateMode) =>
    client.call<void>('storage', 'reset', { mode }),
  moveStatus: () => client.call<MoveStatus | null>('storage', 'move_status'),
  open: () => client.call<void>('storage', 'open'),
  restart: () => client.call<void>('storage', 'restart'),
  onMoveProgress: (handler: (status: MoveStatus) => void): Promise<Unlisten> =>
    client.listen<MoveStatus>(MOVE_PROGRESS_EVENT, handler),
};
