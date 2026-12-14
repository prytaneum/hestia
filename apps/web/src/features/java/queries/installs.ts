import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';

import { type InstallStatus, javaApi } from '@/api/java';
import { setEntry } from '@/lib/keyed-query';

import { installsQuery } from './options';

export function useJavaInstalls() {
  return useQuery(installsQuery).data ?? {};
}

function useStartInstall(start: (id: string) => Promise<void>) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: start,
    onMutate: (id) =>
      setEntry<InstallStatus>(queryClient, installsQuery.queryKey, id, {
        state: 'running',
        done: 0,
        total: 0,
      }),
    onError: () => queryClient.invalidateQueries(installsQuery),
  });
}

export function useInstallJava() {
  return useStartInstall(javaApi.install);
}

export function useUpdateJava() {
  return useStartInstall(javaApi.update);
}

export function useDismissInstall() {
  const queryClient = useQueryClient();
  return (id: string) => {
    setEntry<InstallStatus>(queryClient, installsQuery.queryKey, id, null);
    javaApi.dismissInstall(id);
  };
}
