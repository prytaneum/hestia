import {
  ArrowClockwiseIcon,
  FileTextIcon,
  PlugsIcon,
  WarningCircleIcon,
} from '@phosphor-icons/react';
import { useNavigate } from '@tanstack/react-router';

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

import { crashReport, isPortConflict } from '../model/errors';
import { useLifecycle } from '../queries/lifecycle';
import { logStore, settingsStore } from '../store';

export function ServerNotice({
  server,
  remote,
}: {
  server: Server;
  remote: Remote;
}) {
  const start = useLifecycle('start');
  const navigate = useNavigate();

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
  const report = crashReport(error);

  return (
    <Alert variant="destructive">
      <WarningCircleIcon />
      <AlertTitle>{m['app.servers.status.failed_title']()}</AlertTitle>
      <AlertDescription>{errorMessage(error)}</AlertDescription>
      <AlertAction className="flex items-center gap-1">
        {report && (
          <Button
            variant="outline"
            size="xs"
            onClick={() => {
              logStore.actions.select(server, report);
              navigate({
                to: '/servers/$remote/$serverId',
                params: { remote: server.remote, serverId: server.id },
                search: { tab: 'console' },
              });
            }}
          >
            <FileTextIcon data-icon="inline-start" />
            {m['app.log.crash']()}
          </Button>
        )}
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
