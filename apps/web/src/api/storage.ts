import { client, type Unlisten } from './core/transport';
import type {
  MoveStatus,
  RelocateMode,
  StorageInfo,
} from './generated/desktop';

export type {
  MoveStatus,
  RelocateMode,
  Relocation,
  Scheduled,
  StorageInfo,
  StorageSource,
} from './generated/desktop';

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
