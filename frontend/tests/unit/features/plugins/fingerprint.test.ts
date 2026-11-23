import { describe, expect, it } from 'vitest';
import { shortFingerprint } from '@/features/plugins/lib';

describe('a key fingerprint in short form', () => {
  it('is the first 8 bytes in groups of four digits', () => {
    expect(
      shortFingerprint(
        'A1B2C3D4E5F60718293A4B5C6D7E8F90A1B2C3D4E5F60718293A4B5C6D7E8F90',
      ),
    ).toBe('a1b2 c3d4 e5f6 0718');
  });

  it('keeps whatever is there of a shorter value', () => {
    expect(shortFingerprint('a1b2c3')).toBe('a1b2 c3');
    expect(shortFingerprint('')).toBe('');
  });
});
