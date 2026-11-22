import { useEffect, useRef, useState } from 'react';

export const SPINNER_DELAY_MS = 300;
export const SPINNER_MIN_MS = 400;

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
