import { useCallback, useEffect } from 'react';

import { useActiveTheme } from '@/features/theme';
import { logError } from '@/lib/errors';

import type { Facing, Figure } from '../model/figure';
import type { Inset } from '../model/player-stage';
import { usePlayerView } from './use-player-view';

const NO_INSET: Inset = { top: 0, bottom: 0 };

export function PlayerCanvas({
  figures,
  selected,
  facing = 'front',
  inset = NO_INSET,
  paused = false,
  onPick,
  onStep,
  className,
}: {
  figures: Figure[];
  selected: string;
  facing?: Facing;
  inset?: Inset;
  paused?: boolean;
  onPick?: (id: string) => void;
  onStep?: (by: number) => void;
  className?: string;
}) {
  const theme = useActiveTheme()?.id;
  const load = useCallback(async () => {
    const { PlayerStage } = await import('../model/player-stage');
    return (canvas: HTMLCanvasElement) => new PlayerStage(canvas, inset);
  }, [inset]);
  const { canvas, view: stage } = usePlayerView(load);

  useEffect(() => {
    if (!stage) return;
    stage.onPick = (id) => onPick?.(id);
    stage.onStep = (by) => onStep?.(by);
    stage.show(figures, selected).catch(logError);
  }, [stage, figures, selected, onPick, onStep]);

  useEffect(() => {
    if (theme) stage?.repaint();
  }, [stage, theme]);

  useEffect(() => {
    stage?.pause(paused);
  }, [stage, paused]);

  useEffect(() => {
    stage?.face(facing);
  }, [stage, facing]);

  return (
    <div className={className}>
      <canvas
        ref={canvas}
        className="size-full cursor-grab touch-none active:cursor-grabbing"
      />
    </div>
  );
}
