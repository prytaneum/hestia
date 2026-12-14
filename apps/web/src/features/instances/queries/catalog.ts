import { useQuery } from '@tanstack/react-query';

import { gameVersionsQuery, loadersQuery } from './options';

export function useGameVersions() {
  return useQuery(gameVersionsQuery);
}

export function useLoaders() {
  return useQuery(loadersQuery);
}
