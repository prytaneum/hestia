import { queryOptions } from '@tanstack/react-query';

import { skinsApi } from '@/api/skins';

export const wardrobeKey = ['skins', 'wardrobe'] as const;

export const wardrobeQuery = (account: string) =>
  queryOptions({
    queryKey: [...wardrobeKey, account],
    queryFn: () => skinsApi.wardrobe(account),
  });
