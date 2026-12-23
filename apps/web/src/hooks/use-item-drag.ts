import {
  type PointerEvent as ReactPointerEvent,
  type RefObject,
  useEffect,
  useRef,
  useState,
} from 'react';

import { dropZoneAt, placeDragLabel } from '@/lib/drop-zone';

const THRESHOLD = 6;

export interface ItemDrag<T> {
  items: T[];
  zone: string | null;
}

export function useItemDrag<T>({
  labelRef,
  accepts,
  onDrop,
}: {
  labelRef: RefObject<HTMLElement | null>;
  accepts: (items: T[], zone: string) => boolean;
  onDrop: (items: T[], zone: string) => void;
}) {
  const [drag, setDrag] = useState<ItemDrag<T> | null>(null);
  const latest = useRef({ accepts, onDrop });
  const stopRef = useRef<(() => void) | null>(null);

  useEffect(() => {
    latest.current = { accepts, onDrop };
  });

  useEffect(() => () => stopRef.current?.(), []);

  const start = (event: ReactPointerEvent, items: T[]) => {
    if (event.button !== 0 || event.pointerType === 'touch') return;
    stopRef.current?.();
    const origin = { x: event.clientX, y: event.clientY };
    const controller = new AbortController();
    const { signal } = controller;
    let zone: string | null = null;
    let dragging = false;
    let cancelled = false;

    const stop = () => {
      controller.abort();
      stopRef.current = null;
      setDrag(null);
    };
    stopRef.current = stop;

    window.addEventListener(
      'pointermove',
      ({ clientX: x, clientY: y }) => {
        if (cancelled) return;
        if (!dragging && Math.hypot(x - origin.x, y - origin.y) < THRESHOLD) {
          return;
        }
        dragging = true;
        const over = dropZoneAt({ x, y });
        zone =
          over !== null && latest.current.accepts(items, over) ? over : null;
        placeDragLabel(labelRef.current, { x, y });
        const next = zone;
        setDrag((current) =>
          current?.zone === next && current.items === items
            ? current
            : { items, zone: next },
        );
      },
      { signal },
    );
    window.addEventListener(
      'pointerup',
      () => {
        if (dragging) swallowClick();
        if (dragging && zone !== null) latest.current.onDrop(items, zone);
        stop();
      },
      { signal },
    );
    window.addEventListener('pointercancel', stop, { signal });
    window.addEventListener('blur', stop, { signal });
    window.addEventListener(
      'keydown',
      (key) => {
        if (key.key !== 'Escape' || !dragging) return;
        key.stopPropagation();
        cancelled = true;
        zone = null;
        setDrag(null);
      },
      { signal, capture: true },
    );
  };

  return { drag, start };
}

function swallowClick() {
  const swallow = (event: MouseEvent) => {
    event.stopPropagation();
    event.preventDefault();
  };
  window.addEventListener('click', swallow, { capture: true, once: true });
  setTimeout(
    () => window.removeEventListener('click', swallow, { capture: true }),
    0,
  );
}
