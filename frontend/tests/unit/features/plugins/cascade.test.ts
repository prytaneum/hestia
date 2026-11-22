import { describe, expect, it } from 'vitest';
import { HestiaError } from '@/api';
import { requiredDependents } from '@/features/plugins/manager/cascade';

describe('the disable cascade', () => {
  it('asks only when the daemon refused with the plugins that need it, and names them from the error', () => {
    const required = new HestiaError('conflict', 'required', {
      kind: 'plugin_required',
      plugin: 'servers',
      dependents: ['restart-guard', 'backup-plus'],
    });
    const busy = new HestiaError('conflict', 'busy', {
      kind: 'plugin_busy',
      plugin: 'servers',
    });

    expect(requiredDependents(required)).toEqual([
      'restart-guard',
      'backup-plus',
    ]);
    expect(requiredDependents(busy)).toBeUndefined();
    expect(requiredDependents(new HestiaError('io', 'no info'))).toBeUndefined();
    expect(requiredDependents(new Error('plugin_required'))).toBeUndefined();
    expect(requiredDependents(null)).toBeUndefined();
  });
});
