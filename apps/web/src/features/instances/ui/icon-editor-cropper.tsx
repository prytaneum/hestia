import { type PointerEvent, useRef } from 'react';

import { m } from '@/paraglide/messages.js';

import {
  cropStyle,
  type IconCrop,
  panCrop,
  zoomCrop,
} from '../model/icon-crop';

const KEY_STEP = 0.04;
const WHEEL_STEP = 0.002;
const GUIDES = Array.from({ length: 9 }, (_, index) => `guide-${index}`);

const arrows: Record<string, readonly [number, number] | undefined> = {
  ArrowLeft: [KEY_STEP, 0],
  ArrowRight: [-KEY_STEP, 0],
  ArrowUp: [0, KEY_STEP],
  ArrowDown: [0, -KEY_STEP],
};

export function IconCropper({
  crop,
  onCrop,
}: {
  crop: IconCrop;
  onCrop: (crop: IconCrop) => void;
}) {
  const frame = useRef<HTMLSpanElement>(null);
  const last = useRef<{ x: number; y: number } | null>(null);

  const drag = (event: PointerEvent) => {
    if (!last.current || !frame.current) return;
    const size = frame.current.clientWidth;
    onCrop(
      panCrop(
        crop,
        (event.clientX - last.current.x) / size,
        (event.clientY - last.current.y) / size,
      ),
    );
    last.current = { x: event.clientX, y: event.clientY };
  };
  const release = () => {
    last.current = null;
  };

  return (
    <button
      type="button"
      aria-label={m['app.instances.icon.image.position']()}
      className="group/crop relative grid min-h-0 flex-1 cursor-grab touch-none place-items-center overflow-hidden bg-background ring-1 ring-border outline-none focus-visible:ring-2 focus-visible:ring-ring active:cursor-grabbing"
      onPointerDown={(event) => {
        event.currentTarget.setPointerCapture(event.pointerId);
        last.current = { x: event.clientX, y: event.clientY };
      }}
      onPointerMove={drag}
      onPointerUp={release}
      onPointerCancel={release}
      onWheel={(event) =>
        onCrop(zoomCrop(crop, crop.zoom - event.deltaY * WHEEL_STEP))
      }
      onKeyDown={(event) => {
        const step = arrows[event.key];
        if (!step) return;
        event.preventDefault();
        onCrop(panCrop(crop, ...step));
      }}
    >
      <span ref={frame} className="relative block size-76 max-h-full">
        <CropImage crop={crop} className="opacity-25" />
        <span className="absolute inset-0 overflow-hidden">
          <CropImage crop={crop} />
        </span>
        <span className="absolute inset-0 grid grid-cols-3 ring-1 ring-foreground/80">
          {GUIDES.map((guide) => (
            <span
              key={guide}
              className="border-[0.5px] border-foreground/40 opacity-0 transition-opacity group-active/crop:opacity-100"
            />
          ))}
        </span>
      </span>
      <span className="pointer-events-none absolute bottom-3 bg-background/80 px-2 py-1 text-xs text-muted-foreground transition-opacity group-active/crop:opacity-0">
        {m['app.instances.icon.image.position_hint']()}
      </span>
    </button>
  );
}

export function CropImage({
  crop,
  className = '',
}: {
  crop: IconCrop;
  className?: string;
}) {
  return (
    <img
      src={crop.src}
      alt=""
      draggable={false}
      className={`absolute max-w-none ${className}`}
      style={cropStyle(crop)}
    />
  );
}
