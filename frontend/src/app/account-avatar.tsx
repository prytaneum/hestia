import { useEffect, useRef, useState } from 'react';

import { drawHead, HEAD, loadTexture } from '@/features/skins/lib';
import { remoteImage } from '@/lib/remote-image';
import { cn } from '@/lib/utils';

const FACE = 8;
const MAX_SCALE = 16;

export function AccountAvatar({
  uuid,
  name,
  size = 24,
  texture,
  bust,
  className,
}: {
  uuid: string;
  name: string;
  size?: number;
  texture?: string;
  /**
   * Cache-bust token for the mineatar fallback. Its url is uuid-only, so a skin
   * change reuses it and the browser serves the stale face; pass the equipped
   * skin's key here to force a re-fetch when it changes.
   */
  bust?: string;
  className?: string;
}) {
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const [textureFailed, setTextureFailed] = useState(false);

  const id = bust ? `${uuid}:${bust}` : uuid;
  const [failedId, setFailedId] = useState<string | null>(null);

  useEffect(() => {
    if (!texture) return;
    let live = true;
    setTextureFailed(false);
    loadTexture(texture)
      .then((img) => {
        if (live && canvasRef.current) drawHead(canvasRef.current, img);
      })
      .catch(() => {
        if (live) setTextureFailed(true);
      });
    return () => {
      live = false;
    };
  }, [texture]);

  const scale = Math.min(MAX_SCALE, Math.max(1, Math.round(size / FACE)));
  const edge = scale * FACE;
  const box = cn('shrink-0 overflow-hidden ring-1 ring-border', className);
  const style = { width: edge, height: edge };

  if (texture && !textureFailed) {
    return (
      <canvas
        ref={canvasRef}
        width={HEAD}
        height={HEAD}
        aria-hidden
        style={style}
        className={cn(box, 'bg-muted [image-rendering:pixelated]')}
      />
    );
  }

  if (!uuid || failedId === id) {
    return (
      <span
        style={style}
        className={cn(
          box,
          'grid place-items-center bg-muted font-semibold text-muted-foreground',
        )}
      >
        {name.slice(0, 2).toUpperCase()}
      </span>
    );
  }

  return (
    <img
      src={remoteImage(
        `https://api.mineatar.io/face/${uuid}?scale=${Math.min(MAX_SCALE, scale * 2)}${
          bust ? `&v=${encodeURIComponent(bust)}` : ''
        }`,
      )}
      alt=""
      width={edge}
      height={edge}
      style={style}
      onError={() => setFailedId(id)}
      className={cn(box, 'bg-muted [image-rendering:pixelated]')}
    />
  );
}
