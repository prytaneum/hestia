import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { useCallback } from 'react';

import { javaApi, type Release, type Vendor } from '@/api/java';

import { catalogKey, catalogQuery, updatesQuery, vendorQuery } from './options';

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
        .getQueriesData<Release[]>({ queryKey: catalogKey })
        .flatMap(([, releases]) => releases ?? [])
        .find((release) => release.id === id),
    [queryClient],
  );
}

export function useJavaVendor() {
  return useQuery(vendorQuery);
}

export function useSetJavaVendor() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (vendor: Vendor) => javaApi.setVendor(vendor),
    onSuccess: (_, vendor) => {
      queryClient.setQueryData(vendorQuery.queryKey, vendor);
      queryClient.invalidateQueries({ queryKey: catalogKey });
    },
  });
}
