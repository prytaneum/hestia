import { useQuery } from '@tanstack/react-query';

import { serversEnabled } from '../model/servers-flag';
import { useDaemonPreferences } from '../store';
import { statusQuery } from './options';

export function useServersFlag(): boolean | undefined {
  const local = useQuery(statusQuery).data;
  const { serversOptIn } = useDaemonPreferences();
  return serversEnabled(local, serversOptIn);
}

export function useServersEnabled(): boolean {
  return useServersFlag() === true;
}
