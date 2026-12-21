import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';

import {
  type ExportRequest,
  type InstanceStatus,
  instanceApi,
} from '@/api/instance';
import { setEntry } from '@/lib/keyed-query';

import { exportFormatsQuery, exportTreeQuery, statusesQuery } from './options';

export function useExportFormats() {
  return useQuery(exportFormatsQuery);
}

export function useExportTree(id: string) {
  return useQuery(exportTreeQuery(id));
}

export function useExportInstance(id: string) {
  const queryClient = useQueryClient();
  return useMutation({
    meta: { inlineError: true },
    mutationFn: (request: ExportRequest) =>
      instanceApi.exportInstance(id, request),
    onSuccess: () =>
      setEntry<InstanceStatus>(queryClient, statusesQuery.queryKey, id, {
        state: 'resolving',
      }),
  });
}
