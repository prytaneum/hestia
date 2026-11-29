import { useCallback, useEffect, useRef, useState } from 'react';
import { SPINNER_DELAY_MS, SPINNER_MIN_MS } from './use-delayed-spinner';

export type SaveState = 'idle' | 'saving' | 'saved';

const SAVED_MS = 2000;

export function useSaveState() {
  const [state, setState] = useState<SaveState>('idle');
  const inflight = useRef(false);
  const savedTimer = useRef<number>(undefined);

  useEffect(() => () => window.clearTimeout(savedTimer.current), []);

  const run = useCallback(async (work: () => Promise<unknown>) => {
    if (inflight.current) return;
    inflight.current = true;
    window.clearTimeout(savedTimer.current);

    let spinnerShownAt: number | null = null;
    const spinner = window.setTimeout(() => {
      spinnerShownAt = Date.now();
      setState('saving');
    }, SPINNER_DELAY_MS);

    const ok = await work().then(
      () => true,
      () => false,
    );
    window.clearTimeout(spinner);

    if (spinnerShownAt !== null) {
      const remaining = SPINNER_MIN_MS - (Date.now() - spinnerShownAt);
      if (remaining > 0) {
        await new Promise((resolve) => window.setTimeout(resolve, remaining));
      }
    }
    inflight.current = false;

    if (!ok) {
      setState('idle');
      return;
    }
    setState('saved');
    savedTimer.current = window.setTimeout(() => setState('idle'), SAVED_MS);
  }, []);

  return { state, run };
}
