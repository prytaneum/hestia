import { useQuery } from '@tanstack/react-query';

import { playerLookQuery } from './options';

export function usePlayerLook(uuid: string | null) {
  return useQuery(playerLookQuery(uuid));
}
