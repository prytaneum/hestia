import type { LocalDaemonStatus } from '@/api/daemon';
import { m } from '@/paraglide/messages.js';

export function localStatusLabel(status: LocalDaemonStatus): string {
  switch (status.state) {
    case 'running':
      return m['app.daemon.local.running']({
        version: status.version.version,
      });
    case 'stopped':
      return m['app.daemon.local.stopped']();
    case 'not_installed':
      return m['app.daemon.local.not_installed']();
  }
}

export function localStatusTone(
  status: LocalDaemonStatus,
): 'on' | 'warn' | 'off' {
  switch (status.state) {
    case 'running':
      return 'on';
    case 'stopped':
      return 'warn';
    case 'not_installed':
      return 'off';
  }
}
