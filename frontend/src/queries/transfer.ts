import { queryOptions, useQuery } from '@tanstack/react-query';
import { bytes } from '@/lib/format';
import { parentOf } from '@/lib/path';
import { m } from '@/paraglide/messages.js';
import { dialog, type ExportDone, type ImportDone, system } from '../api';
import type { ExportInput } from '../api/transfer';
import * as api from '../api/transfer';
import { FOOTPRINT, keys } from './core/keys';
import { jobMutation, subjectName } from './jobs';

export const transferQueries = {
  formats: () =>
    queryOptions({
      queryKey: keys.transfer.formats(),
      queryFn: () => api.exportFormats(),
    }),
  contents: (id: string) =>
    queryOptions({
      queryKey: keys.instances.exportContents(id),
      queryFn: () => api.contents(id),
      staleTime: 0,
      gcTime: 0,
    }),
  archive: (path: string) =>
    queryOptions({
      queryKey: keys.transfer.archive(path),
      queryFn: () => api.inspect(path),
      enabled: path.length > 0,
      retry: false,
      staleTime: 0,
      gcTime: 0,
    }),
};

export function useArchiveExtensions(): string[] {
  const { data } = useQuery(transferQueries.formats());
  return [
    ...new Set([
      ...dialog.BASE_ARCHIVE_EXTENSIONS,
      ...(data ?? []).map((format) => format.extension),
    ]),
  ];
}

export const transferMutations = {
  export: (id: string) =>
    jobMutation<ExportDone, ExportInput>({
      mutationKey: [...keys.instances.detail(id), 'export'],
      meta: () => ({
        channel: 'instance.export',
        subject: { kind: 'instance', id },
      }),
      run: (input, job) => api.exportInstance(id, input, job),
      invalidates: () => [[FOOTPRINT]],
      notify: {
        done: (done) => ({
          title: m['instance.export.done']({
            name: subjectName({ kind: 'instance', id }),
          }),
          description: m['instance.export.summary']({
            files: done.files,
            size: bytes(done.sizeBytes),
          }),
          action: {
            label: m['app.action.open_folder'](),
            onClick: () => void system.openPath(parentOf(done.path)),
          },
          warnings: done.warnings,
        }),
      },
    }),
  import: () =>
    jobMutation<ImportDone, { path: string; name?: string }>({
      mutationKey: [...keys.instances.all, 'import'],
      meta: () => ({ channel: 'instance.import' }),
      run: ({ path, name }, job) => api.importInstance(path, name ?? '', job),
      invalidates: () => [keys.instances.list()],
      notify: {
        done: (done) => ({
          title: m['instance.import.done']({ name: done.instance.name }),
          failures: { failed: done.failures.length },
          warnings: done.warnings,
        }),
      },
    }),
};
