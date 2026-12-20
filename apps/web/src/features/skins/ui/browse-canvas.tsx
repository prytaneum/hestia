import { type RefObject, useEffect } from 'react';

import type { Figure } from '../model/figure';
import { usePlayerView } from './use-player-view';

async function loadGallery() {
  const { PlayerGallery } = await import('../model/player-gallery');
  return (canvas: HTMLCanvasElement) => new PlayerGallery(canvas);
}

export function BrowseCanvas({
  figures,
  elements,
}: {
  figures: Figure[];
  elements: RefObject<Map<string, HTMLElement>>;
}) {
  const { canvas, view: gallery } = usePlayerView(loadGallery);

  useEffect(() => {
    gallery?.show(figures, elements.current);
  }, [gallery, figures, elements]);

  return (
    <canvas
      ref={canvas}
      className="pointer-events-none absolute inset-0 size-full"
    />
  );
}
