import { queryOptions, useQuery } from '@tanstack/react-query';

import { appApi } from '@/api/native/app';

const versionQuery = queryOptions({
  queryKey: ['app', 'version'],
  queryFn: appApi.version,
  staleTime: Number.POSITIVE_INFINITY,
});

export function useAppVersion() {
  return useQuery(versionQuery);
}
