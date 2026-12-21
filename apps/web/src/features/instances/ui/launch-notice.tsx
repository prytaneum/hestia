import {
  ArrowClockwiseIcon,
  WarningCircleIcon,
  XIcon,
} from '@phosphor-icons/react';

import type { Instance, InstanceStatus } from '@/api/instance';
import {
  Alert,
  AlertAction,
  AlertDescription,
  AlertTitle,
} from '@/components/ui/alert';
import { Button } from '@/components/ui/button';
import { errorMessage } from '@/lib/errors';
import { m } from '@/paraglide/messages.js';

import { useDismissStatus, useLaunchInstance } from '../queries/session';
import { useLastTarget } from '../store';

export function LaunchNotice({
  instance,
  status,
}: {
  instance: Instance;
  status: InstanceStatus | undefined;
}) {
  const dismiss = useDismissStatus();
  const launch = useLaunchInstance();
  const target = useLastTarget(instance.id);

  if (status?.state !== 'failed' && status?.state !== 'exited') return null;
  const failed = status.state === 'failed';

  return (
    <Alert variant={failed ? 'destructive' : 'default'}>
      <WarningCircleIcon />
      {failed && <AlertTitle>{m['app.instances.status.failed']()}</AlertTitle>}
      <AlertDescription>
        {status.state === 'failed'
          ? errorMessage(status.error)
          : m['app.instances.status.exited_code']({
              code: String(status.code),
            })}
      </AlertDescription>
      <AlertAction className="flex items-center gap-1">
        {failed && (
          <Button
            variant="outline"
            size="xs"
            onClick={() =>
              launch.mutate({ id: instance.id, quickPlay: target })
            }
          >
            <ArrowClockwiseIcon data-icon="inline-start" />
            {m['app.action.retry']()}
          </Button>
        )}
        <Button
          variant="ghost"
          size="icon-xs"
          aria-label={m['app.action.dismiss']()}
          title={m['app.action.dismiss']()}
          onClick={() => dismiss(instance.id)}
        >
          <XIcon />
        </Button>
      </AlertAction>
    </Alert>
  );
}
