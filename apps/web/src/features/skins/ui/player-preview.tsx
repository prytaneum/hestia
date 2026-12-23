import { useMemo } from 'react';

import { useActiveTheme } from '@/features/theme';

import { drawBlankSkin } from '../model/blank-skin';
import type { Figure } from '../model/figure';
import { usePlayerLook } from '../queries/looks';
import { PlayerCanvas } from './player-canvas';

const FIGURE = 'player';

export function PlayerPreview({
  uuid,
  className,
}: {
  uuid: string | null;
  className?: string;
}) {
  const { data: look, isPending } = usePlayerLook(uuid);
  const theme = useActiveTheme()?.mode ?? 'dark';
  const figures = useMemo((): Figure[] => {
    if (isPending) return [];
    return [
      {
        id: FIGURE,
        variant: look?.variant ?? 'classic',
        texture: look?.texture ?? drawBlankSkin(theme),
        cape: look?.cape ?? undefined,
      },
    ];
  }, [look, isPending, theme]);

  return (
    <PlayerCanvas className={className} figures={figures} selected={FIGURE} />
  );
}
