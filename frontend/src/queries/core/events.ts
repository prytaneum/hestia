import { useEffect, useRef } from 'react';
import { onTopic, type Topics } from '../../api';

export function useDaemonEvent<K extends keyof Topics>(
  topic: K,
  handler: (payload: Topics[K]) => void,
): void {
  const handlerRef = useRef(handler);
  handlerRef.current = handler;

  useEffect(() => {
    let disposed = false;
    let off: (() => void) | undefined;
    onTopic(topic, (payload) => handlerRef.current(payload))
      .then((unsubscribe) => {
        if (disposed) unsubscribe();
        else off = unsubscribe;
      })
      .catch(() => {
        // Outside the Tauri shell there are no daemon events to hear.
      });
    return () => {
      disposed = true;
      off?.();
    };
  }, [topic]);
}
