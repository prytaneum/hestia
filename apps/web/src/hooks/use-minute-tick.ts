import { useEffect, useReducer } from 'react';

const MINUTE_MS = 60_000;

export function useMinuteTick() {
  const [, tick] = useReducer((ticks: number) => ticks + 1, 0);

  useEffect(() => {
    const timer = setInterval(tick, MINUTE_MS);
    return () => clearInterval(timer);
  }, []);
}
