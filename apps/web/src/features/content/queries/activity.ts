import { useMutationState, useQuery } from '@tanstack/react-query';
import { useNavigate } from '@tanstack/react-router';

import { m } from '@/paraglide/messages.js';

import type { ContentInstall, PendingUpdate } from './files';
import {
  type installKey,
  installRootKey,
  transferId,
  transfersQuery,
  UPDATE_ALL,
  type updateAllKey,
  updateAllRootKey,
} from './options';

export function useContentActivity() {
  const navigate = useNavigate();
  const transfers = useQuery(transfersQuery).data ?? {};
  const installs = useMutationState({
    filters: { mutationKey: installRootKey, status: 'pending' },
    select: (mutation) => ({
      id: mutation.mutationId,
      key: mutation.options.mutationKey as ReturnType<typeof installKey>,
      page: mutation.meta?.page,
      install: mutation.state.variables as ContentInstall,
    }),
  });
  const updates = useMutationState({
    filters: { mutationKey: updateAllRootKey, status: 'pending' },
    select: (mutation) => ({
      id: mutation.mutationId,
      key: mutation.options.mutationKey as ReturnType<typeof updateAllKey>,
      page: mutation.meta?.page,
      updates: mutation.state.variables as PendingUpdate[],
    }),
  });

  return [
    ...installs.map(({ id, key: [, , hostId], page, install }) => {
      const transfer = transfers[transferId(hostId, install.request.projectId)];
      return {
        id: `content:${id}`,
        title: install.title,
        done: transfer?.done ?? 0,
        total: transfer?.total ?? 0,
        open: () => page && navigate(page(install.folder.kind)),
      };
    }),
    ...updates.map(({ id, key: [, , hostId], page, updates: pending }) => {
      const transfer = transfers[transferId(hostId, UPDATE_ALL)];
      return {
        id: `content:${id}`,
        title: m['app.content.notice.updating']({
          count: String(pending.length),
        }),
        done: transfer?.done ?? 0,
        total: pending.length,
        unit: 'count' as const,
        open: () => page && navigate(page()),
      };
    }),
  ];
}
