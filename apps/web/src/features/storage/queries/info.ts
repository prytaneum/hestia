import { useMutation, useQuery } from '@tanstack/react-query';

import { storageApi } from '@/api/storage';

import { infoQuery, sizeQuery } from './options';

export function useStorageInfo() {
  return useQuery(infoQuery);
}

export function useStorageSize() {
  return useQuery(sizeQuery);
}

export function useOpenHome() {
  return useMutation({ mutationFn: storageApi.open });
}

export function useRestart() {
  return useMutation({ mutationFn: storageApi.restart });
}
