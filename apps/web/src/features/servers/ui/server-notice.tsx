import {
  ArrowClockwiseIcon,
  PlugsIcon,
  WarningCircleIcon,
} from '@phosphor-icons/react';

import type { Remote } from '@/api/daemon';
import type { Server } from '@/api/server';
import {
  Alert,
  AlertAction,
  AlertDescription,
  AlertTitle,
} from '@/components/ui/alert';
import { Button } from '@/components/ui/button';
import { linkLabel, RecoverButton, remoteLabel } from '@/features/daemon';
import { errorMessage } from '@/lib/errors';
import { m } from '@/paraglide/messages.js';

import { isPortConflict } from '../model/errors';
import { useLifecycle } from '../queries/lifecycle';
import { settingsStore } from '../store';

export function ServerNotice({
  server,
  remote,
}: {
  server: Server;
  remote: Remote;
}) {
  const start = useLifecycle('start');

  if (remote.state !== 'connected') {
    return (
      <Alert>
        <WarningCircleIcon />
        <AlertTitle>{remoteLabel(remote)}</AlertTitle>
        <AlertDescription>{linkLabel(remote)}</AlertDescription>
        <AlertAction>
          <RecoverButton remote={remote} />
        </AlertAction>
      </Alert>
    );
  }

  if (server.status.state !== 'failed') return null;
  const { error } = server.status;

  return (
    <Alert variant="destructive">
      <WarningCircleIcon />
      <AlertTitle>{m['app.servers.status.failed_title']()}</AlertTitle>
      <AlertDescription>{errorMessage(error)}</AlertDescription>
      <AlertAction className="flex items-center gap-1">
        {isPortConflict(error) && (
          <Button
            variant="outline"
            size="xs"
            onClick={() => settingsStore.actions.open(server, 'network')}
          >
            <PlugsIcon data-icon="inline-start" />
            {m['app.servers.action.change_port']()}
          </Button>
        )}
        <Button
          variant="outline"
          size="xs"
          disabled={start.isPending}
          onClick={() => start.mutate(server)}
        >
          <ArrowClockwiseIcon data-icon="inline-start" />
          {m['app.action.retry']()}
        </Button>
      </AlertAction>
    </Alert>
  );
}
