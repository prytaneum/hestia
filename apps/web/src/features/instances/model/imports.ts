import type { ImportCandidate, Instance } from '@/api/instance';
import type { FileFilter } from '@/api/native/dialog';

export function nameKey(name: string) {
  return name.trim().toLowerCase();
}

export function existingNames(instances: readonly Instance[]) {
  return new Set(instances.map((instance) => nameKey(instance.name)));
}

export function isImportable(candidate: ImportCandidate) {
  return candidate.loader !== null;
}

export function defaultSelection(
  candidates: readonly ImportCandidate[],
  existing: ReadonlySet<string>,
) {
  return new Set(
    candidates
      .filter(
        (candidate) =>
          isImportable(candidate) && !existing.has(nameKey(candidate.name)),
      )
      .map((candidate) => candidate.folder),
  );
}

export const IMPORT_FILTERS: FileFilter[] = [
  { name: 'Modpack or instance', extensions: ['mrpack', 'zip', 'hestia'] },
];
