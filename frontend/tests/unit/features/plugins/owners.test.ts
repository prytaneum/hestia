import { describe, expect, it } from 'vitest';
import {
  blockedBy,
  disabledKinds,
  isShown,
} from '@/features/plugins/owners';

const plugins = (off: string[]) =>
  ['servers', 'instances', 'content'].map((id) => ({
    id,
    state: off.includes(id) ? ('disabled' as const) : ('enabled' as const),
  }));

describe('a disabled owner', () => {
  it('hides its navigation, slots and settings tabs, and only its own', () => {
    const list = plugins(['instances']);
    expect(isShown('/instances', list)).toBe(false);
    expect(isShown('/screenshots', list)).toBe(false);
    expect(isShown('settings.instances', list)).toBe(false);
    expect(isShown('/servers', list)).toBe(true);
    expect(isShown('entry.content', list)).toBe(true);
    expect(isShown('/', list)).toBe(true);
  });

  it('redirects its routes, detail pages included', () => {
    const list = plugins(['servers', 'content']);
    expect(blockedBy('/servers', list)).toBe('servers');
    expect(blockedBy('/servers/smp', list)).toBe('servers');
    expect(blockedBy('/browse/mod', list)).toBe('content');
    expect(blockedBy('/instances/vanilla', list)).toBeUndefined();
    expect(blockedBy('/serversmp', list)).toBeUndefined();
  });

  it('shows the library one row per disabled kind, and every page while the list is unknown', () => {
    expect(disabledKinds(plugins(['servers']))).toEqual(['server']);
    expect(disabledKinds(plugins(['instances', 'servers']))).toEqual([
      'server',
      'instance',
    ]);
    expect(disabledKinds(plugins([]))).toEqual([]);
    expect(disabledKinds(undefined)).toEqual([]);
    expect(isShown('/servers', undefined)).toBe(true);
    expect(blockedBy('/servers', undefined)).toBeUndefined();
  });
});
