import { describe, expect, it } from 'vitest';

import { memGb, RateMeter } from '@/lib/format';

describe('memGb', () => {
  it('reads the unit rather than assuming gigabytes', () => {
    expect(memGb('8G')).toBe(8);
    expect(memGb('8192M')).toBe(8);
    expect(memGb('8388608K')).toBe(8);
    expect(memGb('4g')).toBe(4);
  });

  it('rounds to the gigabyte the surfaces offer, never below one', () => {
    expect(memGb('6656M')).toBe(7);
    expect(memGb('512M')).toBe(1);
  });

  it('falls back to 4 for anything unparseable', () => {
    expect(memGb('')).toBe(4);
    expect(memGb('8')).toBe(4);
    expect(memGb('4GB')).toBe(4);
  });
});

describe('RateMeter', () => {
  it('reports nothing until a full window has elapsed', () => {
    const meter = new RateMeter();
    expect(meter.observe(0, 0)).toBe(0);
    expect(meter.observe(1000, 100)).toBe(0);
  });

  it('averages over the window rather than over each burst', () => {
    const meter = new RateMeter();
    meter.observe(0, 0);
    expect(meter.observe(1000, 1000)).toBe(1000);
  });

  it('treats a counter going backwards as a new stream', () => {
    const meter = new RateMeter();
    meter.observe(0, 0);
    meter.observe(1000, 1000);
    expect(meter.observe(10, 2000)).toBe(0);
  });
});
