import { useCallback, useEffect, useRef, useState } from 'react';

export type SaveState = 'idle' | 'saving' | 'saved';

const SPINNER_DELAY_MS = 300;
const SPINNER_MIN_MS = 400;
const SAVED_MS = 2000;

export function useSaveState() {
  const [state, setState] = useState<SaveState>('idle');
  const inflight = useRef(false);
  const savedTimer = useRef<number>(undefined);

  useEffect(() => () => window.clearTimeout(savedTimer.current), []);

  const run = useCallback(
    async (work: () => Promise<unknown>): Promise<unknown> => {
      if (inflight.current) return null;
      inflight.current = true;
      window.clearTimeout(savedTimer.current);

      let spinnerShownAt: number | null = null;
      const spinner = window.setTimeout(() => {
        spinnerShownAt = Date.now();
        setState('saving');
      }, SPINNER_DELAY_MS);

      const error = await work().then(
        () => null,
        (reason: unknown) => reason ?? new Error('save failed'),
      );
      window.clearTimeout(spinner);

      if (spinnerShownAt !== null) {
        const remaining = SPINNER_MIN_MS - (Date.now() - spinnerShownAt);
        if (remaining > 0) {
          await new Promise((resolve) => window.setTimeout(resolve, remaining));
        }
      }
      inflight.current = false;

      if (error !== null) {
        setState('idle');
        return error;
      }
      setState('saved');
      savedTimer.current = window.setTimeout(() => setState('idle'), SAVED_MS);
      return null;
    },
    [],
  );

  return { state, run };
}
