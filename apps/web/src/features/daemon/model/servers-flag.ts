import type { LocalDaemonStatus, Remote } from '@/api/daemon';

export function localDaemonFound(local: LocalDaemonStatus | undefined) {
  return local !== undefined && local.state !== 'not_installed';
}

export function hasPaired(remotes: Remote[] | undefined) {
  return remotes?.some((remote) => !remote.local) ?? false;
}

export function serversEnabled(
  local: LocalDaemonStatus | undefined,
  remotes: Remote[] | undefined,
  optIn: boolean,
): boolean | undefined {
  if (optIn || hasPaired(remotes)) return true;
  if (!local || !remotes) return undefined;
  return localDaemonFound(local);
}
