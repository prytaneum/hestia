import { describe, expect, it } from 'vitest';
import type { GrantedPermission, Inspection } from '@/api';
import {
  isFirstFromAuthor,
  reviewRows,
  takesEntries,
} from '@/features/plugins/review/rows';

const permission = (
  name: string,
  rest: Partial<GrantedPermission> = {},
): GrantedPermission => ({
  permission: name,
  tier: 'sandboxed',
  prompt: name,
  optional: false,
  entries: false,
  ...rest,
});

const inspection = (
  id: string,
  permissions: GrantedPermission[],
  rest: Partial<Inspection> = {},
): Inspection => ({
  id,
  name: '',
  version: '1.0.0',
  grant: {
    permissions,
    contributes: [],
    requires: ['hestia:servers'],
    dependencies: [{ id: 'log-kit', range: '^0.4' }],
    schedules: [{ id: 'rotate', every: '6h' }],
  },
  warnings: [],
  plan: [],
  approvalDigest: 'digest',
  ...rest,
});

describe('an inspection as review rows', () => {
  it('lists dangerous permissions first and keeps the members apart', () => {
    const rows = reviewRows(
      inspection(
        'tidy',
        [
          permission('read'),
          permission('spawn', { tier: 'unrestricted' }),
          permission('run', {
            scope: {
              kind: 'programs',
              values: [],
              unhashed: [],
              programs: [
                { path: '/bin/wrap', args: [], sha256: '', wrapper: true },
              ],
            },
          }),
        ],
        { plan: [inspection('log-kit', [permission('logs')])] },
      ),
    );

    expect(rows.name).toBe('tidy');
    expect(rows.permissions.map((held) => held.permission)).toEqual([
      'spawn',
      'run',
      'read',
    ]);
    expect(rows.needs).toEqual(['hestia:servers', 'log-kit ^0.4']);
    expect(rows.schedules).toEqual([{ id: 'rotate', every: '6h' }]);
    expect(rows.plan.map((member) => member.id)).toEqual(['log-kit']);
    expect(rows.plan[0]?.permissions.map((held) => held.permission)).toEqual([
      'logs',
    ]);
  });

  it('asks for entries only when a granted permission takes them', () => {
    const permissions = [
      permission('read'),
      permission('console', { optional: true, entries: true }),
    ];

    expect(takesEntries(permissions, [])).toBe(false);
    expect(takesEntries(permissions, ['console'])).toBe(true);
    expect(
      takesEntries([permission('files', { entries: true })], []),
    ).toBe(true);
  });

  it('calls an author new until one of the installed plugins has the key', () => {
    const signer = { repository: 'community', fingerprint: 'aa', official: false };

    expect(isFirstFromAuthor(signer, ['bb'])).toBe(true);
    expect(isFirstFromAuthor(signer, ['bb', 'aa'])).toBe(false);
    expect(isFirstFromAuthor(undefined, [])).toBe(false);
  });
});
