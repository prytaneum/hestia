import type { ImportCandidate, LoaderKind, RunsOn } from '@/api/instance';
import type { FileFilter } from '@/api/native/dialog';
import { nameKey } from '@/lib/names';

export type RunsOnChoice = Partial<Pick<RunsOn, 'loader' | 'gameVersion'>>;

export function isUnsupported(candidate: ImportCandidate): boolean {
  return candidate.loader === null && candidate.loaderName !== null;
}

export function isUnknown(candidate: ImportCandidate): boolean {
  return (
    !isUnsupported(candidate) &&
    (candidate.loader === null || candidate.gameVersion === null)
  );
}

export function runsOn(
  candidate: ImportCandidate,
  choice: RunsOnChoice | undefined,
): { loader: LoaderKind | null; gameVersion: string | null } {
  return {
    loader: choice?.loader ?? candidate.loader,
    gameVersion: choice?.gameVersion ?? candidate.gameVersion,
  };
}

export function isImportable(
  candidate: ImportCandidate,
  choice?: RunsOnChoice,
): boolean {
  if (isUnsupported(candidate)) return false;
  const { loader, gameVersion } = runsOn(candidate, choice);
  return loader !== null && gameVersion !== null;
}

export function chosenRunsOn(
  candidate: ImportCandidate,
  choice: RunsOnChoice | undefined,
): RunsOn | null {
  const { loader, gameVersion } = runsOn(candidate, choice);
  return isUnknown(candidate) && loader && gameVersion
    ? { loader, gameVersion }
    : null;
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
