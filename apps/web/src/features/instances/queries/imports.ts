import { useQuery } from '@tanstack/react-query';

import { type RunsOn, transferApi } from '@/api/instance';

import { importCandidatesQuery, importSourcesQuery } from './options';
import { useCreateAndStart } from './packs';

export function useImportSources() {
  return useQuery(importSourcesQuery);
}

export function useImportCandidates(source: string, root: string | null) {
  return useQuery({
    ...importCandidatesQuery(source, root ?? ''),
    enabled: root !== null,
  });
}

export function useImportInstance() {
  return useCreateAndStart(
    ({
      source,
      root,
      folder,
      runsOn,
    }: {
      source: string;
      root: string;
      folder: string;
      runsOn: RunsOn | null;
    }) => transferApi.importInstance(source, root, folder, runsOn),
  );
}
