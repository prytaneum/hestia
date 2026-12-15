import { useQuery } from '@tanstack/react-query';

import type { LoaderKind } from '@/api/instance';

import { hasLoaderVersions } from '../model/loader';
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

export function useLoaderVersions(loader: LoaderKind, game: string) {
  return useQuery({
    ...loaderVersionsQuery(loader, game),
    enabled: hasLoaderVersions(loader) && game !== '',
  });
}
