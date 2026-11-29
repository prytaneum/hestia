import { createContext, useContext } from 'react';
import type { Target } from '../lib';

export const TargetCtx = createContext<Target | null>(null);

export function useTarget(): Target | null {
  return useContext(TargetCtx);
}
