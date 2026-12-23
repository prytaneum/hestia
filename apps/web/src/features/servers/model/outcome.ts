import type { Server, ServerStatus } from '@/api/server';
import { errorMessage } from '@/lib/errors';
import type { Notice } from '@/lib/notify';
import { m } from '@/paraglide/messages.js';

import { isCopyInterrupted } from './errors';
import { isPreparing } from './status';

export function outcomeNotice(
  { name, status: prev }: Server,
  next: ServerStatus,
): Notice | null {
  if (next.state === prev.state) return null;
  if (next.state === 'failed') {
    if (isCopyInterrupted(next.error)) return null;
    return {
      level: 'error',
      title: m['app.servers.notice.failed']({ name }),
      body: errorMessage(next.error),
    };
  }
  if (next.state === 'stopped' && isInstalling(prev)) {
    return { level: 'success', title: m['app.servers.notice.ready']({ name }) };
  }
  return null;
}

function isInstalling(status: ServerStatus): boolean {
  return isPreparing(status) && status.state !== 'starting';
}
