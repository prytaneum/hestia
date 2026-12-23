import type { DaemonBinary, LocalDaemonStatus } from '@/api/daemon';
import { m } from '@/paraglide/messages.js';

export function runningExecutable(status: LocalDaemonStatus) {
  return status.state === 'running' ? status.version.executable : undefined;
}

export function needsRestart(
  status: LocalDaemonStatus,
  binary: DaemonBinary | null,
): boolean {
  return (
    status.state === 'running' &&
    binary !== null &&
    !binary.missing &&
    runningExecutable(status) !== binary.path
  );
}

export function binaryOrigin(binary: DaemonBinary): string {
  if (binary.missing) return m['app.daemon.binary.missing']();
  return binary.custom
    ? m['app.daemon.binary.custom']()
    : m['app.daemon.binary.detected']();
}
