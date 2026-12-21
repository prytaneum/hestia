import { PlayIcon } from '@phosphor-icons/react';

import { Button } from '@/components/ui/button';
import { m } from '@/paraglide/messages.js';

export function StartButton({
  pending,
  onStart,
}: {
  pending: boolean;
  onStart: () => void;
}) {
  return (
    <Button size="sm" disabled={pending} onClick={onStart}>
      <PlayIcon data-icon="inline-start" />
      {pending ? m['app.daemon.starting']() : m['app.daemon.start']()}
    </Button>
  );
}
