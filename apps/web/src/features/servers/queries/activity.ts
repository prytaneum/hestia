import { useNavigate } from '@tanstack/react-router';

import { isPreparing, stageLabel } from '../model/status';
import { useRemoteServers } from './servers';

export function useServerActivity() {
  const { groups } = useRemoteServers();
  const navigate = useNavigate();

  return groups
    .filter(({ remote }) => remote.state === 'connected')
    .flatMap(({ servers = [] }) =>
      servers.flatMap(({ remote, id, name, status }) => {
        if (!isPreparing(status)) return [];
        const progress = 'done' in status ? status : undefined;
        return [
          {
            id: `server:${remote}:${id}`,
            title: name,
            detail: stageLabel(status),
            done: progress?.done ?? 0,
            total: progress?.total ?? 0,
            open: () =>
              navigate({
                to: '/servers/$remote/$serverId',
                params: { remote, serverId: id },
              }),
          },
        ];
      }),
    );
}
