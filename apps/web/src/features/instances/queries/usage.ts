import { useQuery } from '@tanstack/react-query';

import { usageQuery } from './options';

export function useInstanceUsage(id: string) {
  return useQuery(usageQuery(id));
}
