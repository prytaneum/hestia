import { ArrowClockwiseIcon } from '@phosphor-icons/react';

import type { Remote } from '@/api/daemon';
import { Button } from '@/components/ui/button';
import { m } from '@/paraglide/messages.js';

import { useRetryRemote } from '../queries/remotes';
import { useStartDaemon } from '../queries/status';
import { StartButton } from './start-button';

export function RecoverButton({ remote }: { remote: Remote }) {
  const start = useStartDaemon();
  const retry = useRetryRemote();

  return remote.local ? (
    <StartButton pending={start.isPending} onStart={() => start.mutate()} />
  ) : (
    <Button
      variant="outline"
      size="sm"
      disabled={retry.isPending || remote.state === 'connecting'}
      onClick={() => retry.mutate(remote.name)}
    >
      <ArrowClockwiseIcon data-icon="inline-start" />
      {m['app.action.retry']()}
    </Button>
  );
}
