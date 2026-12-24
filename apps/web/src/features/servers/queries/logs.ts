import { useQuery } from '@tanstack/react-query';

import type { Server } from '@/api/server';

import { logFilesQuery, logTextQuery } from './options';

export function useLogFiles(server: Server, enabled: boolean) {
  return useQuery({ ...logFilesQuery(server), enabled });
}

export function useLogText(server: Server, path: string | null) {
  return useQuery(logTextQuery(server, path));
}
