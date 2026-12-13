import { ArrowClockwiseIcon } from '@phosphor-icons/react';

import type { RelocateMode, Scheduled } from '@/api/storage';
import {
  Alert,
  AlertAction,
  AlertDescription,
  AlertTitle,
} from '@/components/ui/alert';
import { Button } from '@/components/ui/button';
import { m } from '@/paraglide/messages.js';

import { useRestart } from './queries';

const scheduledLabel: Record<RelocateMode, () => string> = {
  switch: m['app.storage.scheduled.switch'],
  move: m['app.storage.scheduled.move'],
};

export function RestartAlert({ scheduled }: { scheduled: Scheduled }) {
  const restart = useRestart();

  return (
    <Alert>
      <ArrowClockwiseIcon />
      <AlertTitle>{m['app.settings.storage.restart_title']()}</AlertTitle>
      <AlertDescription>
        <p>{scheduledLabel[scheduled.mode]()}</p>
        <p className="truncate font-mono" title={scheduled.to}>
          {scheduled.to}
        </p>
      </AlertDescription>
      <AlertAction>
        <Button
          size="xs"
          disabled={restart.isPending}
          onClick={() => restart.mutate()}
        >
          {m['app.storage.scheduled.restart']()}
        </Button>
      </AlertAction>
    </Alert>
  );
}
