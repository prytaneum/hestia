import { expect, it } from 'vitest';
import type { ProvisionProgress } from '@/api';
import { overallRatio } from '@/components/display/provision-progress';

it.each([
  ['a single unit', { current: 50, total: 200 }, 0.25],
  ['an unknown extent', { current: 100, total: 0 }, 0],
  ['an overshoot', { current: 300, total: 200 }, 1],
  ['a batch at a unit’s start', { item: 3, items: 4, total: 100 }, 0.5],
  ['a batch mid unit', { item: 3, items: 4, current: 50, total: 100 }, 0.625],
  ['a cached unit with no bytes', { item: 2, items: 4 }, 0.25],
])('measures %s', (_, over, ratio) => {
  const progress = { phase: 'client', current: 0, total: 0, ...over };
  expect(overallRatio(progress as ProvisionProgress)).toBe(ratio);
});
