import { useMutationState, useQuery } from '@tanstack/react-query';

import type { Folder, ProviderId } from '@/api/content';

import type { ContentInstall } from './files';
import {
  installKey,
  plansQuery,
  type Transfer,
  transferId,
  transfersQuery,
} from './options';

export interface PendingInstall {
  key: string;
  provider: ProviderId;
  projectId: string;
  folder: Folder;
  title: string;
  iconUrl: string | null;
  version: string | null;
  versionId: string | null;
  dependency: boolean;
  transfer: Transfer | undefined;
}

export type SessionStatus = 'pending' | 'success' | 'error';

export interface SessionInstall {
  key: string;
  install: ContentInstall;
  status: SessionStatus;
}

export const projectKey = (provider: ProviderId, projectId: string) =>
  `${provider}:${projectId}`;

export function usePendingInstalls(hostId: string): PendingInstall[] {
  const plans = useQuery(plansQuery).data ?? {};
  const transfers = useQuery(transfersQuery).data ?? {};
  const installs = useMutationState({
    filters: { mutationKey: installKey(hostId), status: 'pending' },
    select: (mutation) => mutation.state.variables as ContentInstall,
  });

  return installs
    .filter((install) => !install.update)
    .flatMap(({ folder, request, title, iconUrl }) => {
      const { provider, projectId } = request;
      const id = transferId(hostId, projectId);
      const primary: PendingInstall = {
        key: projectKey(provider, projectId),
        provider,
        projectId,
        folder,
        title,
        iconUrl: iconUrl ?? null,
        version: null,
        versionId: request.versionId ?? null,
        dependency: false,
        transfer: transfers[id],
      };
      const plan = plans[id];
      if (!plan) return [primary];
      return plan.map((item) =>
        item.projectId === projectId
          ? { ...primary, version: item.version }
          : {
              ...primary,
              key: projectKey(provider, item.projectId),
              projectId: item.projectId,
              title: item.title,
              iconUrl: item.iconUrl,
              version: item.version,
              versionId: null,
              dependency: true,
              transfer: undefined,
            },
      );
    });
}

export function useInstallSession(
  hostId: string,
  since: number,
): SessionInstall[] {
  const installs = useMutationState({
    filters: {
      mutationKey: installKey(hostId),
      predicate: (mutation) => mutation.state.submittedAt >= since,
    },
    select: (mutation) => ({
      install: mutation.state.variables as ContentInstall,
      status: mutation.state.status,
    }),
  });

  const latest = new Map<string, SessionInstall>();
  for (const { install, status } of installs) {
    if (install.update || status === 'idle') continue;
    const key = projectKey(install.request.provider, install.request.projectId);
    latest.set(key, { key, install, status });
  }
  return [...latest.values()];
}
