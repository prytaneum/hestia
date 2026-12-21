import { useQuery } from '@tanstack/react-query';

import type { Instance } from '@/api/instance';

import { quickPlaySupportQuery } from './options';

export function useQuickPlaySupport({ id, gameVersion }: Instance) {
  return useQuery(quickPlaySupportQuery(id, gameVersion)).data;
}
