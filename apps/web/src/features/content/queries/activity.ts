import { useMutationState, useQuery } from '@tanstack/react-query';
import { useNavigate } from '@tanstack/react-router';

import type { ContentKind } from '@/api/content';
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
      install: mutation.state.variables as ContentInstall,
    }),
  });
  const updates = useMutationState({
    filters: { mutationKey: updateAllRootKey, status: 'pending' },
    select: (mutation) => ({
      id: mutation.mutationId,
      key: mutation.options.mutationKey as ReturnType<typeof updateAllKey>,
      updates: mutation.state.variables as PendingUpdate[],
    }),
  });

  const openTab = (instanceId: string, kind?: ContentKind) => () =>
    navigate({
      to: '/instances/$instanceId',
      params: { instanceId },
      search: { tab: kind === 'world' ? 'worlds' : 'content' },
    });

  return [
    ...installs.map(({ id, key: [, , instanceId], install }) => {
      const transfer =
        transfers[transferId(instanceId, install.request.projectId)];
      return {
        id: `content:${id}`,
        title: install.title,
        done: transfer?.done ?? 0,
        total: transfer?.total ?? 0,
        open: openTab(instanceId, install.folder.kind),
      };
    }),
    ...updates.map(({ id, key: [, , instanceId], updates: pending }) => {
      const transfer = transfers[transferId(instanceId, UPDATE_ALL)];
      return {
        id: `content:${id}`,
        title: m['app.content.notice.updating']({
          count: String(pending.length),
        }),
        done: transfer?.done ?? 0,
        total: pending.length,
        unit: 'count' as const,
        open: openTab(instanceId),
      };
    }),
  ];
}
