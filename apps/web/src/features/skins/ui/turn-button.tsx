import { ArrowsClockwiseIcon } from '@phosphor-icons/react';
import { cn } from 'cn';

import { Button } from '@/components/ui/button';
import { m } from '@/paraglide/messages.js';

import type { Facing } from '../model/figure';

export function TurnButton({
  facing,
  onTurn,
  className,
}: {
  facing: Facing;
  onTurn: (facing: Facing) => void;
  className?: string;
}) {
  return (
    <Button
      type="button"
      variant="ghost"
      size="sm"
      className={cn('text-muted-foreground', className)}
      onClick={() => onTurn(facing === 'front' ? 'back' : 'front')}
    >
      <ArrowsClockwiseIcon data-icon="inline-start" />
      {m['app.skins.turn_around']()}
    </Button>
  );
}
