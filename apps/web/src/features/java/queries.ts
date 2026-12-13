import {
  queryOptions,
  useMutation,
  useQuery,
  useQueryClient,
} from '@tanstack/react-query';
import { useCallback, useEffect } from 'react';

import {
  type InstallEvent,
  type InstallStatus,
  javaApi,
  type Release,
  type Vendor,
} from '@/api/java';

export type Installs = Record<string, InstallStatus>;

const javaKey = ['java'] as const;
const CATALOG_STALE_MS = 5 * 60_000;
const UPDATES_STALE_MS = 10 * 60_000;

const runtimesQuery = queryOptions({
  queryKey: [...javaKey, 'runtimes'],
  queryFn: javaApi.runtimes,
  staleTime: 0,
});

const catalogQuery = (major: number) =>
  queryOptions({
    queryKey: [...javaKey, 'catalog', major],
    queryFn: () => javaApi.catalog(major),
    staleTime: CATALOG_STALE_MS,
  });

const updatesQuery = queryOptions({
  queryKey: [...javaKey, 'updates'],
  queryFn: javaApi.updates,
  staleTime: UPDATES_STALE_MS,
});

const detectedQuery = queryOptions({
  queryKey: [...javaKey, 'detected'],
  queryFn: javaApi.detect,
});

const vendorQuery = queryOptions({
  queryKey: [...javaKey, 'vendor'],
  queryFn: javaApi.vendor,
  staleTime: Number.POSITIVE_INFINITY,
});

const installsQuery = queryOptions({
  queryKey: [...javaKey, 'installs'],
  queryFn: async (): Promise<Installs> =>
    Object.fromEntries(
      (await javaApi.installStatus()).map(({ id, ...status }) => [id, status]),
    ),
  staleTime: 0,
});

export function useJavaRuntimes() {
  return useQuery(runtimesQuery);
}

export function useJavaCatalog(major: number) {
  return useQuery(catalogQuery(major));
}

export function useJavaUpdates() {
  return useQuery(updatesQuery);
}

export function useFindRelease() {
  const queryClient = useQueryClient();
  return useCallback(
    (id: string) =>
      queryClient
        .getQueriesData<Release[]>({ queryKey: [...javaKey, 'catalog'] })
        .flatMap(([, releases]) => releases ?? [])
        .find((release) => release.id === id),
    [queryClient],
  );
}

export function useDetectedJava() {
  return useQuery(detectedQuery);
}

export function useJavaVendor() {
  return useQuery(vendorQuery);
}

function useSetInstall() {
  const queryClient = useQueryClient();
  return useCallback(
    (id: string, status: InstallStatus | null) =>
      queryClient.setQueryData<Installs>(
        installsQuery.queryKey,
        (prev = {}) => {
          const { [id]: _, ...rest } = prev;
          return status ? { ...rest, [id]: status } : rest;
        },
      ),
    [queryClient],
  );
}

export function useJavaInstalls() {
  const queryClient = useQueryClient();
  const setInstall = useSetInstall();

  useEffect(() => {
    let unlisten: (() => void) | undefined;
    let cancelled = false;

    const apply = ({ id, ...status }: InstallEvent) => {
      if (status.state !== 'completed') {
        setInstall(id, status);
        return;
      }
      setInstall(id, null);
      queryClient.invalidateQueries(runtimesQuery);
      queryClient.invalidateQueries(updatesQuery);
    };

    javaApi.onInstallProgress(apply).then((fn) => {
      if (cancelled) fn();
      else unlisten = fn;
    });

    return () => {
      cancelled = true;
      unlisten?.();
    };
  }, [queryClient, setInstall]);

  return useQuery(installsQuery).data ?? {};
}

export function useInstallJava() {
  const setInstall = useSetInstall();
  return useMutation({
    mutationFn: javaApi.install,
    onMutate: (id) => setInstall(id, { state: 'running', done: 0, total: 0 }),
  });
}

export function useUpdateJava() {
  const setInstall = useSetInstall();
  return useMutation({
    mutationFn: javaApi.update,
    onMutate: (id) => setInstall(id, { state: 'running', done: 0, total: 0 }),
  });
}

export function useDismissInstall() {
  const setInstall = useSetInstall();
  return (id: string) => {
    setInstall(id, null);
    javaApi.dismissInstall(id);
  };
}

export function useRemoveJava() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: javaApi.remove,
    onSettled: () => {
      queryClient.invalidateQueries(runtimesQuery);
      queryClient.invalidateQueries(updatesQuery);
      queryClient.invalidateQueries(detectedQuery);
    },
  });
}

export function useAddCustomJava() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: javaApi.addCustom,
    onSuccess: (runtime) => {
      queryClient.invalidateQueries(runtimesQuery);
      queryClient.setQueryData(detectedQuery.queryKey, (prev) =>
        prev?.filter((detected) => detected.executable !== runtime.executable),
      );
    },
  });
}

export function useSetJavaVendor() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (vendor: Vendor) => javaApi.setVendor(vendor),
    onSuccess: (_, vendor) => {
      queryClient.setQueryData(vendorQuery.queryKey, vendor);
      queryClient.invalidateQueries({ queryKey: [...javaKey, 'catalog'] });
    },
  });
}
