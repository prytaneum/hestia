import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';

import { contentApi } from '@/api/content';
import { notify } from '@/lib/notify';
import { m } from '@/paraglide/messages.js';

import { keyQuery, providersQuery, searchKey } from './options';

export function useProviders() {
  return useQuery(providersQuery);
}

export function useCurseForgeKey() {
  return useQuery(keyQuery);
}

export function useSetCurseForgeKey() {
  const queryClient = useQueryClient();
  return useMutation({
    meta: { inlineError: true },
    mutationFn: contentApi.setCurseforgeKey,
    onSuccess: (_, key) => {
      notify({
        level: 'success',
        title: key
          ? m['app.content.notice.key_saved']()
          : m['app.content.notice.key_removed'](),
      });
      queryClient.invalidateQueries(keyQuery);
      queryClient.invalidateQueries(providersQuery);
      queryClient.removeQueries({ queryKey: searchKey });
    },
  });
}
