import { cn } from 'cn';
import { useState } from 'react';

const FACE = 8;
const MAX_SCALE = 16;

export function AccountAvatar({
  uuid,
  name,
  size = 32,
  className,
}: {
  uuid: string | null;
  name: string;
  size?: number;
  className?: string;
}) {
  const [failedUuid, setFailedUuid] = useState<string | null>(null);

  const style = { width: size, height: size };
  const box = cn(
    'shrink-0 overflow-hidden bg-sidebar-accent ring-1 ring-sidebar-border',
    className,
  );

  if (uuid === null || failedUuid === uuid) {
    return (
      <span
        style={style}
        className={cn(
          box,
          'grid place-items-center text-[10px] font-semibold text-muted-foreground',
        )}
      >
        {name.slice(0, 2).toUpperCase()}
      </span>
    );
  }

  const scale = Math.min(MAX_SCALE, Math.max(1, Math.round(size / FACE) * 2));

  return (
    <img
      src={`https://api.mineatar.io/face/${uuid.replaceAll('-', '')}?scale=${scale}`}
      alt=""
      width={size}
      height={size}
      style={style}
      onError={() => setFailedUuid(uuid)}
      className={cn(box, '[image-rendering:pixelated]')}
    />
  );
}
