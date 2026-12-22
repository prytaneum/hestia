import { useQuery } from '@tanstack/react-query';

import { serversEnabled } from '../model/servers-flag';
import { useDaemonPreferences } from '../store';
import { remotesQuery, statusQuery } from './options';

export function useServersFlag(): boolean | undefined {
  const status = useQuery(statusQuery);
  const remotes = useQuery(remotesQuery);
  const { serversOptIn } = useDaemonPreferences();
  return serversEnabled(
    status.data,
    remotes.data ?? (remotes.isError ? [] : undefined),
    serversOptIn,
  );
}

export function useServersEnabled(): boolean {
  return useServersFlag() === true;
}
