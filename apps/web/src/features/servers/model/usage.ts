import type { Usage } from '@/api/core/usage';

const SAMPLE_INTERVAL_MS = 1000;
const USAGE_CAPACITY = 120;

export const USAGE_WINDOW_MS = USAGE_CAPACITY * SAMPLE_INTERVAL_MS;

export function withSample(samples: Usage[], next: Usage): Usage[] {
  return [
    ...samples.filter(({ time }) => time > next.time - USAGE_WINDOW_MS),
    next,
  ];
}
