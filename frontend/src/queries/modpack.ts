import { queryOptions } from '@tanstack/react-query';
import { m } from '@/paraglide/messages.js';
import type {
  EntryKind,
  InstalledModpack,
  ModpackDone,
  ModpackFilePreview,
  ModpackRemoveResult,
  ModpackTarget,
  ModpackUpdate,
} from '../api';
import type { PackRef } from '../api/modpack';
import * as api from '../api/modpack';
import { entryScope, entryTarget, keys } from './core/keys';
import { mutation } from './core/mutation';
import { type JobOutcome, jobMutation } from './jobs';

function packOutcome(title: string, done: ModpackDone): JobOutcome {
  return {
    title,
    failures: {
      failed: done.failures.length,
      total: done.pack.files.length + done.failures.length,
    },
    warnings: done.warnings,
  };
}

interface InstallInput {
  pack: PackRef;
  target: ModpackTarget;
  eula?: boolean;
  port?: number;
}

type UpdateInput = api.PackMove;

function invalidates(kind: EntryKind, id: string) {
  const scope = entryScope(kind);
  return [scope.detail(id), scope.all];
}

export const modpackQueries = {
  status: (kind: EntryKind, id: string) =>
    queryOptions({
      queryKey: entryScope(kind).modpack(id),
      queryFn: (): Promise<InstalledModpack | null> =>
        api.status(entryTarget(kind, id)),
    }),
  updatePreview: (kind: EntryKind, id: string, path: string) =>
    queryOptions({
      queryKey: [...entryScope(kind).modpack(id), 'preview', path],
      queryFn: (): Promise<ModpackFilePreview> =>
        api.previewUpdate(entryTarget(kind, id), path),
      staleTime: 0,
      gcTime: 0,
    }),
  updateCheck: (
    kind: EntryKind,
    id: string,
    enabled = true,
    gameVersion = '',
  ) =>
    queryOptions({
      queryKey: [...entryScope(kind).modpack(id), 'check', gameVersion],
      queryFn: (): Promise<ModpackUpdate | null> =>
        api.checkUpdate(entryTarget(kind, id), gameVersion),
      enabled,
      staleTime: 10 * 60_000,
      retry: false,
    }),
};

export const modpackMutations = {
  install: (kind: EntryKind) =>
    jobMutation<ModpackDone, InstallInput>({
      mutationKey: ['modpack', kind, 'install'],
      meta: () => ({ channel: `${kind}.modpack.install` }),
      run: ({ pack, target, eula, port }, job) =>
        kind === 'server'
          ? api.installServer(pack, target, { eula, port }, job)
          : api.installInstance(pack, target, job),
      invalidates: () => [keys.servers.all, keys.instances.all],
      notify: {
        done: (done) =>
          packOutcome(
            m['content.modpack.install_into']({ name: done.entryName }),
            done,
          ),
      },
    }),
  update: (kind: EntryKind, id: string) =>
    jobMutation<ModpackDone, UpdateInput>({
      mutationKey: [...entryScope(kind).modpack(id), 'update'],
      meta: () => ({
        channel: `${kind}.modpack.update`,
        subject: { kind, id },
      }),
      run: (to, job) => api.update(entryTarget(kind, id), to, job),
      invalidates: () => invalidates(kind, id),
      notify: {
        done: (done) =>
          packOutcome(m['app.toast.updated']({ name: done.entryName }), done),
      },
    }),
  remove: (kind: EntryKind, id: string) =>
    mutation<ModpackRemoveResult, { keepContent: boolean }>({
      mutationKey: [...entryScope(kind).modpack(id), 'remove'],
      mutationFn: ({ keepContent }) =>
        api.remove(entryTarget(kind, id), keepContent),
      invalidates: () => invalidates(kind, id),
    }),
};
