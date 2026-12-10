import { PauseCircleIcon, WarningCircleIcon } from '@phosphor-icons/react';
import { Empty } from '@/components/layout/empty';
import { Button } from '@/components/ui/button';
import { m } from '@/paraglide/messages.js';
import type { Phase } from './watchdog';

export function PausedNotice({
  plugin,
  onResume,
}: {
  plugin: string;
  onResume: () => void;
}) {
  return (
    <div role="alert">
      <Empty
        icon={PauseCircleIcon}
        action={
          <Button variant="outline" onClick={onResume}>
            {m['plugin.ui.resume']()}
          </Button>
        }
      >
        {m['plugin.ui.paused']({ plugin })}
      </Empty>
    </div>
  );
}

export function WorkerNotice({
  plugin,
  phase,
  onRestart,
  onResume,
}: {
  plugin: string;
  phase: Phase;
  onRestart: () => void;
  onResume: () => void;
}) {
  if (phase === 'paused') {
    return <PausedNotice plugin={plugin} onResume={onResume} />;
  }
  if (phase !== 'unresponsive') return null;
  return (
    <div role="alert">
      <Empty
        tone="destructive"
        icon={WarningCircleIcon}
        action={
          <Button variant="outline" onClick={onRestart}>
            {m['plugin.ui.restart']()}
          </Button>
        }
      >
        {m['plugin.ui.unresponsive']({ plugin })}
      </Empty>
    </div>
  );
}
