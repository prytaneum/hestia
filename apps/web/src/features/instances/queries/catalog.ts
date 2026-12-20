import { useQuery } from '@tanstack/react-query';

import type { LoaderKind } from '@/api/instance';

import { findLoader } from '../model/loader';
import {
  gameVersionsQuery,
  loadersQuery,
  loaderVersionsQuery,
} from './options';

export function useGameVersions(loader: LoaderKind) {
  return useQuery(gameVersionsQuery(loader));
}

export function useLoaders() {
  return useQuery(loadersQuery);
}

export function useLoader(id: LoaderKind) {
  return useQuery({
    ...loadersQuery,
    select: (loaders) => findLoader(loaders, id),
  }).data;
}

export function useLoaderName(id: LoaderKind): string {
  return useLoader(id)?.name ?? id;
}

export function useLoaderVersions(loader: LoaderKind, game: string) {
  const hasVersions = useLoader(loader)?.hasVersions ?? false;
  return useQuery({
    ...loaderVersionsQuery(loader, game),
    enabled: hasVersions && game !== '',
  });
}
