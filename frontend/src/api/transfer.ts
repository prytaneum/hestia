import { call } from './core/ipc';
import { type JobRun, runJob } from './core/jobs';
import type {
  ArchiveEntry,
  ArchiveInfo,
  ExportDone,
  ExportFormat,
  ExportFormatInfo,
  ImportDone,
} from './types/transfer';

export function exportFormats(): Promise<ExportFormatInfo[]> {
  return call('instance.export.formats');
}

export function contents(instance: string): Promise<ArchiveEntry[]> {
  return call('instance.export.contents', { instance });
}

export function inspect(path: string): Promise<ArchiveInfo> {
  return call('instance.import.inspect', { path });
}

export interface ExportInput {
  format: ExportFormat;
  destination?: string;
  exclude?: string[];
}

export function exportInstance(
  instance: string,
  input: ExportInput,
  job: JobRun,
): Promise<ExportDone> {
  return runJob(
    'instance.export',
    {
      instance,
      format: input.format,
      destination: input.destination ?? '',
      exclude: input.exclude ?? [],
    },
    job,
  );
}

export function importInstance(
  path: string,
  name = '',
  job: JobRun,
): Promise<ImportDone> {
  return runJob('instance.import', { path, name }, job);
}
