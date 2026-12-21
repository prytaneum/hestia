import type { LocalDaemonStatus } from '@/api/daemon';

export function localDaemonFound(local: LocalDaemonStatus | undefined) {
  return local !== undefined && local.state !== 'not_installed';
}

export function serversEnabled(
  local: LocalDaemonStatus | undefined,
  optIn: boolean,
): boolean | undefined {
  if (optIn) return true;
  if (!local) return undefined;
  return localDaemonFound(local);
}
