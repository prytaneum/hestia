import { type ReactNode, useCallback, useMemo, useState } from 'react';

import { useOnboarding } from '../state';
import { TourContext, type TourControls } from './context';
import { type TourId, tours } from './registry';
import { Spotlight } from './spotlight';

export function TourProvider({ children }: { children: ReactNode }) {
  const onboarding = useOnboarding();
  const [run, setRun] = useState<TourControls['run']>(null);

  const { seen, welcomed, ready, update } = onboarding;

  const start = useCallback(
    (id: TourId) => {
      setRun({ id, index: 0 });
      if (!seen.includes(id)) update({ seen: [...seen, id] });
    },
    [seen, update],
  );

  const controls = useMemo<TourControls>(() => {
    const steps = run ? tours[run.id] : [];
    const stop = () => setRun(null);
    const go = (index: number) => {
      if (index < 0 || index >= steps.length) stop();
      else setRun((current) => (current ? { ...current, index } : current));
    };

    return {
      run,
      steps,
      step: run ? (steps[run.index] ?? null) : null,
      start,
      go,
      next: () => go((run?.index ?? 0) + 1),
      back: () => go((run?.index ?? 0) - 1),
      stop,
      seen: (id) => seen.includes(id),
      idle: ready && welcomed && run === null,
    };
  }, [run, start, seen, ready, welcomed]);

  return (
    <TourContext.Provider value={controls}>
      {children}
      <Spotlight />
    </TourContext.Provider>
  );
}
