import { queryOptions } from '@tanstack/react-query';

import { profilesApi } from '@/api/profiles';
import { skinsApi } from '@/api/skins';

const LOOK_STALE_MS = 10 * 60_000;

export const wardrobeKey = ['skins', 'wardrobe'] as const;

export const wardrobeQuery = (account: string) =>
  queryOptions({
    queryKey: [...wardrobeKey, account],
    queryFn: () => skinsApi.wardrobe(account),
  });

export const playerLookQuery = (uuid: string | null) =>
  queryOptions({
    queryKey: ['skins', 'look', uuid],
    queryFn: uuid ? () => profilesApi.look(uuid) : () => null,
    staleTime: LOOK_STALE_MS,
    retry: false,
  });
