import { useQuery } from '@tanstack/react-query';
import { configQueries } from '@/queries/config';

export function useDeveloperMode(): boolean {
  return useQuery(configQueries.value('plugins.developer')).data === true;
}
