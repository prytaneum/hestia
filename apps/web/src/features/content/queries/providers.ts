import {
  skipToken,
  useMutation,
  useQuery,
  useQueryClient,
} from '@tanstack/react-query';

import {
  catalogOf,
  type ProviderId,
  type ProviderInfo,
  shareProviderKey,
} from '@/api/content';
import type { Remote } from '@/api/daemon';
import { useRemote } from '@/features/daemon';
import { notify } from '@/lib/notify';
import { m } from '@/paraglide/messages.js';

import { lacksKey } from '../model/keys';
import type { KeyTarget } from '../store';
import { providersKey, providersQuery, searchKey } from './options';

export function useProviders(catalog: string | null) {
  return useQuery(providersQuery(catalog));
}

export function useRemoteProvider(remote: Remote, id: ProviderId) {
  const query = providersQuery(remote.name);
  return useQuery({
    ...query,
    queryFn: remote.state === 'connected' ? query.queryFn : skipToken,
    select: (providers) => providers.find((provider) => provider.id === id),
  }).data;
}

export function useProviderName(catalog: string | null) {
  const providers = useProviders(catalog).data;
  return (id: ProviderId) =>
    providers?.find((provider) => provider.id === id)?.name ?? id;
}

export function useMissingKey(
  catalog: string | null,
  id: ProviderId | undefined,
): ProviderInfo | undefined {
  return useQuery({
    ...providersQuery(catalog),
    enabled: id !== undefined,
    select: (providers) =>
      providers.find((provider) => provider.id === id && lacksKey(provider)),
  }).data;
}

export function useKeyHolder(catalog: string | null): Remote | null {
  const remote = useRemote(catalog ?? '');
  return remote && !remote.sharesHome ? remote : null;
}

export type KeyChange =
  | { type: 'set'; key: string }
  | { type: 'share' }
  | { type: 'remove' };

export function useChangeKey({ provider, remote }: KeyTarget) {
  const queryClient = useQueryClient();
  return useMutation({
    meta: { inlineError: true },
    mutationFn: async (change: KeyChange) => {
      if (change.type === 'share' && remote) {
        await shareProviderKey(provider.id, remote.name);
        return;
      }
      await catalogOf(remote?.name ?? null).setKey(
        provider.id,
        change.type === 'set' ? change.key : null,
      );
    },
    onSuccess: async (_, { type }) => {
      notify({
        level: 'success',
        title:
          type === 'remove'
            ? m['app.content.notice.key_removed']()
            : m['app.content.notice.key_saved'](),
      });
      queryClient.removeQueries({ queryKey: searchKey });
      await queryClient.invalidateQueries({ queryKey: providersKey });
    },
  });
}
