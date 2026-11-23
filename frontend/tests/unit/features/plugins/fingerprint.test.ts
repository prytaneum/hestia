import { describe, expect, it } from 'vitest';
import { shortFingerprint } from '@/features/plugins/lib';

describe('a key fingerprint in short form', () => {
  it('is the first 8 bytes in groups of four digits', () => {
    expect(
      shortFingerprint(
        'a1b2c3d4e5f60718293a4b5c6d7e8f90a1b2c3d4e5f60718293a4b5c6d7e8f90',
      ),
    ).toBe('a1b2 c3d4 e5f6 0718');
  });
});
