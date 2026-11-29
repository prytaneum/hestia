import { call } from './core/ipc';
import { type JobRun, runJob } from './core/jobs';
import type { EntryTarget } from './types/error';
import type {
  InstalledModpack,
  ModpackDone,
  ModpackFilePreview,
  ModpackMove,
  ModpackRef,
  ModpackRemoveResult,
  ModpackTarget,
  ModpackUpdate,
} from './types/modpack';

export type PackRef = Partial<ModpackRef>;

export function installInstance(
  pack: PackRef,
  target: ModpackTarget,
  job: JobRun,
): Promise<ModpackDone> {
  return runJob('instance.modpack.install', { ...pack, target }, job);
}

export function installServer(
  pack: PackRef,
  target: ModpackTarget,
  options: { eula?: boolean; port?: number },
  job: JobRun,
): Promise<ModpackDone> {
  return runJob('server.modpack.install', { ...pack, target, ...options }, job);
}

export type PackMove = Partial<ModpackMove>;

export function update(
  target: EntryTarget,
  to: PackMove,
  job: JobRun,
): Promise<ModpackDone> {
  return runJob(`${target.kind}.modpack.update`, { target, to }, job);
}

export function previewUpdate(
  target: EntryTarget,
  path: string,
): Promise<ModpackFilePreview> {
  return call(`${target.kind}.modpack.preview_update`, { target, path });
}

export async function status(
  target: EntryTarget,
): Promise<InstalledModpack | null> {
  const result = await call(`${target.kind}.modpack.status`, { target });
  return result.pack ?? null;
}

export async function checkUpdate(
  target: EntryTarget,
  gameVersion = '',
): Promise<ModpackUpdate | null> {
  const result = await call(`${target.kind}.modpack.check_update`, {
    target,
    gameVersion,
  });
  return result.update ?? null;
}

export function remove(
  target: EntryTarget,
  keepContent: boolean,
): Promise<ModpackRemoveResult> {
  return call(`${target.kind}.modpack.remove`, { target, keepContent });
}
