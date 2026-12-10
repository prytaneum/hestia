import { describe, expect, it } from 'vitest';
import type { ErrorInfo } from '@/api';
import { errorMessage, errorMessageFromInfo, HestiaError } from '@/api';

const info = (value: Record<string, unknown>) => value as unknown as ErrorInfo;

describe('errorMessageFromInfo', () => {
  it.each([
    [
      'the variant’s own fields',
      { kind: 'account_not_found', reference: 'steve' },
      "No account matches 'steve'.",
    ],
    [
      'a token field, labelled',
      { kind: 'already_exists', entry: 'server', name: 'smp' },
      /^(?!.*\{).*smp/,
    ],
    [
      'a list field, each token labelled',
      { kind: 'mutually_exclusive', options: ['project', 'url'] },
      'project, download URL',
    ],
    [
      'a closed reason, worded',
      { kind: 'archive_invalid', format: 'zip', reason: 'not_an_archive' },
      'This zip archive could not be read: the file is incomplete or not a zip archive.',
    ],
    [
      'a reason that carries data',
      {
        kind: 'config_invalid',
        key: 'view-distance',
        reason: { out_of_range: { min: 3, max: 32 } },
      },
      "Invalid value for 'view-distance': it must be between 3 and 32.",
    ],
  ])('interpolates %s', (_, value, rendered) => {
    expect(errorMessageFromInfo(info(value))).toMatch(rendered);
  });
});

describe('errorMessage', () => {
  it('prefers the variant message and falls back to the code, never the raw text', () => {
    const known = info({ kind: 'account_not_found', reference: 'steve' });
    expect(errorMessage(new HestiaError('handler_error', 'raw', known))).toBe(
      "No account matches 'steve'.",
    );
    for (const error of [
      new HestiaError('not_found', 'raw', info({ kind: 'nope' })),
      new HestiaError('timeout', 'raw'),
    ]) {
      expect(errorMessage(error)).not.toBe('raw');
      expect(errorMessage(error)).not.toBe('');
    }
  });
});
