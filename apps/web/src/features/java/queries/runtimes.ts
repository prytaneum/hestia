import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';

import { javaApi, type Runtime } from '@/api/java';
import { notify } from '@/lib/notify';
import { m } from '@/paraglide/messages.js';

import { runtimeLabel } from '../model/labels';
import { detectedQuery, runtimesQuery, updatesQuery } from './options';

export function useJavaRuntimes() {
  return useQuery(runtimesQuery);
}

export function useDetectedJava() {
  return useQuery(detectedQuery);
}

export function useRemoveJava() {
  const queryClient = useQueryClient();
  return useMutation({
    meta: { inlineError: true },
    mutationFn: (runtime: Runtime) => javaApi.remove(runtime.id),
    onSuccess: (_, runtime) =>
      notify({
        level: 'success',
        title: m['app.settings.java.notice.removed']({
          name: runtimeLabel(runtime),
        }),
      }),
    onSettled: () => {
      queryClient.invalidateQueries(runtimesQuery);
      queryClient.invalidateQueries(updatesQuery);
      queryClient.invalidateQueries(detectedQuery);
    },
  });
}

export function useAddCustomJava() {
  const queryClient = useQueryClient();
  return useMutation({
    meta: { inlineError: true },
    mutationFn: javaApi.addCustom,
    onSuccess: (runtime) => {
      queryClient.invalidateQueries(runtimesQuery);
      queryClient.setQueryData(detectedQuery.queryKey, (prev) =>
        prev?.filter((detected) => detected.executable !== runtime.executable),
      );
    },
  });
}
