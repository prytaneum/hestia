import type { InstanceStatus } from '@/api/instance';
import { errorMessage } from '@/lib/errors';
import type { Notice } from '@/lib/notify';
import { m } from '@/paraglide/messages.js';

import { isCrash, isPreparing } from './status';

export function outcomeNotice(
  name: string,
  prev: InstanceStatus | undefined,
  next: InstanceStatus,
): Notice | null {
  if (next.state === 'failed') {
    return {
      level: 'error',
      title: m['app.instances.notice.failed']({ name }),
      body: errorMessage(next.error),
    };
  }
  if (next.state === 'exited' && prev?.state === 'running' && isCrash(next)) {
    return {
      level: 'error',
      title: m['app.instances.notice.crashed']({ name }),
      body: m['app.instances.status.exited_code']({ code: String(next.code) }),
    };
  }
  if (next.state === 'idle' && isPreparing(prev) && !exported(prev)) {
    return {
      level: 'success',
      title: m['app.instances.notice.ready']({ name }),
    };
  }
  return null;
}

function exported(prev: InstanceStatus | undefined) {
  return prev?.state === 'exporting';
}
