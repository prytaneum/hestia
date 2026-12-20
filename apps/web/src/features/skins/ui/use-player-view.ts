import { useEffect, useRef, useState } from 'react';

import { logError } from '@/lib/errors';

import type { PlayerView } from '../model/player-view';

export function usePlayerView<T extends PlayerView>(
  load: () => Promise<(canvas: HTMLCanvasElement) => T>,
) {
  const canvas = useRef<HTMLCanvasElement>(null);
  const [view, setView] = useState<T | null>(null);

  useEffect(() => {
    let created: T | undefined;
    let cancelled = false;
    load()
      .then((create) => {
        if (cancelled || !canvas.current) return;
        created = create(canvas.current);
        setView(created);
      })
      .catch(logError);
    return () => {
      cancelled = true;
      created?.dispose();
    };
  }, [load]);

  return { canvas, view };
}
