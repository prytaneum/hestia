import { useEffect } from 'react';

export function useSubscription(subscribe: () => Promise<() => void>) {
  useEffect(() => {
    let unlisten: (() => void) | undefined;
    let cancelled = false;

    subscribe().then((fn) => {
      if (cancelled) fn();
      else unlisten = fn;
    });

    return () => {
      cancelled = true;
      unlisten?.();
    };
  }, [subscribe]);
}
