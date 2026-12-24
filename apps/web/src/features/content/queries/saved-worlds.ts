import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';

import { notify } from '@/lib/notify';
import { m } from '@/paraglide/messages.js';

import type {
  ContentHost,
  ContentStore,
  SavedWorld,
  WorldStore,
} from '../model/host';
import { hostKey, savedWorldsQuery } from './options';

const NONE = { data: [] as SavedWorld[], isPending: false, error: null };

export function useSavedWorlds(store: ContentStore) {
  const query = useQuery(savedWorldsQuery(store));
  return store.worlds ? query : NONE;
}

export function useSwitchWorld(
  { store, onWorldChange }: ContentHost,
  worlds: WorldStore,
) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (world: string) => worlds.use(world),
    onSuccess: () => {
      onWorldChange?.();
      return queryClient.invalidateQueries({ queryKey: hostKey(store.id) });
    },
  });
}

export function useDownloadWorld(worlds: WorldStore) {
  return useMutation({
    mutationFn: ({ world, target }: { world: string; target: string }) =>
      worlds.download(world, target),
    onSuccess: (_, { world }) =>
      notify({
        level: 'success',
        title: m['app.content.notice.downloaded']({ name: world }),
      }),
  });
}
