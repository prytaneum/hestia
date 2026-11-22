import { useEffect, useRef, useState } from 'react';
import { SPINNER_DELAY_MS, SPINNER_MIN_MS } from '@/hooks/use-save-state';

/** True once `active` has held for the spinner delay, and for the minimum time after it shows. */
export function useDelayedSpinner(active: boolean): boolean {
  const [shown, setShown] = useState(false);
  const shownAt = useRef(0);

  useEffect(() => {
    const wait = active
      ? SPINNER_DELAY_MS
      : Math.max(0, SPINNER_MIN_MS - (Date.now() - shownAt.current));
    const timer = window.setTimeout(() => {
      if (active) shownAt.current = Date.now();
      setShown(active);
    }, wait);
    return () => window.clearTimeout(timer);
  }, [active]);

  return shown;
}
