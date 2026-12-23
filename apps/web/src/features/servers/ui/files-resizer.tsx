import { m } from '@/paraglide/messages.js';

const MIN = 180;
const MAX = 480;
const STEP = 16;

export function FilesResizer({
  width,
  onResize,
}: {
  width: number;
  onResize: (width: number) => void;
}) {
  const resize = (next: number) =>
    onResize(Math.round(Math.min(Math.max(next, MIN), MAX)));

  return (
    <hr
      aria-label={m['app.servers.files.resize']()}
      aria-orientation="vertical"
      aria-valuemin={MIN}
      aria-valuemax={MAX}
      aria-valuenow={width}
      tabIndex={0}
      className="relative m-0 h-auto w-px shrink-0 cursor-col-resize touch-none self-stretch border-0 bg-border outline-none after:absolute after:inset-y-0 after:-inset-x-1 hover:bg-ember focus-visible:bg-ember"
      onPointerDown={(event) => {
        event.preventDefault();
        event.currentTarget.setPointerCapture(event.pointerId);
      }}
      onPointerMove={(event) => {
        const { currentTarget: handle, pointerId, clientX } = event;
        if (!handle.hasPointerCapture(pointerId)) return;
        const left = handle.parentElement?.getBoundingClientRect().left ?? 0;
        resize(clientX - left);
      }}
      onKeyDown={(event) => {
        if (event.key === 'ArrowLeft') resize(width - STEP);
        else if (event.key === 'ArrowRight') resize(width + STEP);
      }}
    />
  );
}
