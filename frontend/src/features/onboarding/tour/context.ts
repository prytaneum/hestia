import { createContext, useContext } from 'react';

import type { TourId, TourStep } from './registry';

interface TourRun {
  id: TourId;
  index: number;
}

export interface TourControls {
  run: TourRun | null;
  steps: readonly TourStep[];
  step: TourStep | null;
  start: (id: TourId) => void;
  go: (index: number) => void;
  next: () => void;
  back: () => void;
  stop: () => void;
  seen: (id: TourId) => boolean;
  idle: boolean;
}

export const TourContext = createContext<TourControls | null>(null);

export function useTour(): TourControls {
  const controls = useContext(TourContext);
  if (!controls) throw new Error('useTour used outside TourProvider');
  return controls;
}
