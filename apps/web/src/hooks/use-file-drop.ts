import { useCallback, useEffect, useRef, useState } from 'react';

import { type DropPoint, fileDropApi } from '@/api/native/file-drop';
import { dropZoneAt, placeDragLabel } from '@/lib/drop-zone';

import { useSubscription } from './use-subscription';

export interface FileDrag {
  count: number;
  zone: string | null;
}

export function useFileDrop<T extends HTMLElement>({
  onDrop,
  disabled = false,
}: {
  onDrop: (paths: string[], zone: string | null) => void;
  disabled?: boolean;
}) {
  const ref = useRef<T>(null);
  const [drag, setDrag] = useState<FileDrag | null>(null);
  const latest = useRef({ onDrop, disabled });

  useEffect(() => {
    latest.current = { onDrop, disabled };
  });

  const subscribe = useCallback(() => {
    let paths: string[] = [];
    const accepts = (point: DropPoint) =>
      !latest.current.disabled &&
      paths.length > 0 &&
      isWithin(ref.current, point);

    return fileDropApi.listen((event) => {
      if (event.type === 'leave') {
        paths = [];
        setDrag(null);
        return;
      }
      if (event.type === 'drop') {
        paths = event.paths;
        const accepted = accepts(event.point);
        paths = [];
        setDrag(null);
        if (accepted) {
          latest.current.onDrop(event.paths, dropZoneAt(event.point));
        }
        return;
      }
      if (event.type === 'enter') paths = event.paths;
      if (!accepts(event.point)) {
        setDrag(null);
        return;
      }
      const count = paths.length;
      const zone = dropZoneAt(event.point);
      placeDragLabel(ref.current, event.point);
      setDrag((current) =>
        current?.count === count && current.zone === zone
          ? current
          : { count, zone },
      );
    });
  }, []);

  useSubscription(subscribe);

  return { ref, drag };
}

function isWithin(element: HTMLElement | null, { x, y }: DropPoint) {
  if (!element) return false;
  const target = document.elementFromPoint(x, y);
  return target !== null && element.contains(target);
}
