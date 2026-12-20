import { CaretLeftIcon, CaretRightIcon } from '@phosphor-icons/react';

import { Button } from '@/components/ui/button';
import { m } from '@/paraglide/messages.js';

import type { Facing, Figure } from '../model/figure';
import { PlayerCanvas } from './player-canvas';

const CONTROLS = { top: 64, bottom: 184 };

export function WardrobeStage({
  figures,
  selected,
  facing,
  paused,
  onSelect,
  onPick,
}: {
  figures: Figure[];
  selected: string;
  facing: Facing;
  paused: boolean;
  onSelect: (id: string) => void;
  onPick: (id: string) => void;
}) {
  const step = (by: number) => {
    const index = figures.findIndex(({ id }) => id === selected);
    onSelect(figures[(index + by + figures.length) % figures.length].id);
  };

  return (
    <div className="absolute inset-0">
      <PlayerCanvas
        className="size-full"
        inset={CONTROLS}
        figures={figures}
        selected={selected}
        facing={facing}
        paused={paused}
        onPick={onPick}
        onStep={step}
      />
      {figures.length > 1 && (
        <>
          <Button
            variant="ghost"
            size="icon-lg"
            aria-label={m['app.skins.previous']()}
            title={m['app.skins.previous']()}
            className="absolute top-1/2 left-4"
            onClick={() => step(-1)}
          >
            <CaretLeftIcon className="size-5" />
          </Button>
          <Button
            variant="ghost"
            size="icon-lg"
            aria-label={m['app.skins.next']()}
            title={m['app.skins.next']()}
            className="absolute top-1/2 right-4"
            onClick={() => step(1)}
          >
            <CaretRightIcon className="size-5" />
          </Button>
        </>
      )}
    </div>
  );
}
