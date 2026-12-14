import { queryOptions } from '@tanstack/react-query';

import { type InstallStatus, javaApi } from '@/api/java';
import { type ById, byId } from '@/lib/by-id';

export type Installs = ById<InstallStatus>;

const javaKey = ['java'] as const;
export const catalogKey = [...javaKey, 'catalog'] as const;
const CATALOG_STALE_MS = 5 * 60_000;
const UPDATES_STALE_MS = 10 * 60_000;

export const runtimesQuery = queryOptions({
  queryKey: [...javaKey, 'runtimes'],
  queryFn: javaApi.runtimes,
  staleTime: 0,
});

export const catalogQuery = (major: number) =>
  queryOptions({
    queryKey: [...catalogKey, major],
    queryFn: () => javaApi.catalog(major),
    staleTime: CATALOG_STALE_MS,
  });

export const updatesQuery = queryOptions({
  queryKey: [...javaKey, 'updates'],
  queryFn: javaApi.updates,
  staleTime: UPDATES_STALE_MS,
});

export const detectedQuery = queryOptions({
  queryKey: [...javaKey, 'detected'],
  queryFn: javaApi.detect,
});

export const vendorQuery = queryOptions({
  queryKey: [...javaKey, 'vendor'],
  queryFn: javaApi.vendor,
  staleTime: Number.POSITIVE_INFINITY,
});

export const installsQuery = queryOptions({
  queryKey: [...javaKey, 'installs'],
  queryFn: async (): Promise<Installs> =>
    byId<InstallStatus>(await javaApi.installStatus()),
  staleTime: 0,
});
