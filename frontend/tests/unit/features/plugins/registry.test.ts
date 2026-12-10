import { beforeEach, describe, expect, it } from 'vitest';
import type { PluginInfo } from '@/api';
import {
  contributions,
  registerPage,
  resetPages,
} from '@/features/plugins/lib/registry';

const watcher = (patch: Partial<PluginInfo> = {}): PluginInfo => ({
  id: 'watcher',
  name: 'Watcher',
  kind: 'wasm',
  source: 'repository',
  version: '0.1.0',
  state: 'enabled',
  requires: [],
  commands: [],
  optional: [],
  hasIcon: false,
  hasReadme: false,
  contributes: {
    pages: [
      { id: 'overview', title: 'Overview', slot: 'nav' },
      { id: 'health', title: 'Health', slot: 'entry', kind: 'server' },
      { id: 'tools', title: 'Tools', slot: 'detail' },
    ],
    actions: [
      { id: 'scan', title: 'Scan', target: 'server', command: 'scan' },
      { id: 'sweep', title: 'Sweep', target: 'library' },
    ],
    widgets: [{ id: 'status', title: 'Status', target: 'library' }],
  },
  entries: { all: false, ids: ['smp'] },
  ...patch,
});

const builtin = (id: string, state: PluginInfo['state'] = 'enabled') =>
  watcher({
    id,
    kind: 'builtin',
    contributes: { pages: [], actions: [], widgets: [] },
    entries: undefined,
    state,
  });

const ids = (found: { id: string }[]) => found.map((item) => item.id);
const smp = { kind: 'server', id: 'smp' } as const;

describe('the contribution registry', () => {
  beforeEach(resetPages);

  it('lists a plugin only while it is on, and a built-in page only while its built-in is', () => {
    registerPage({
      plugin: 'servers',
      id: 'overview',
      nav: {
        to: '/servers',
        label: () => 'Servers',
        icon: () => null,
        match: ['/servers'],
      },
    });
    const on = [builtin('servers'), watcher()];
    expect(ids(contributions(on).pages)).toEqual([
      'overview',
      'overview',
      'tools',
    ]);
    expect(ids(contributions([builtin('servers', 'disabled')]).pages)).toEqual(
      [],
    );
    expect(ids(contributions([watcher({ state: 'disabled' })]).pages)).toEqual(
      [],
    );
    expect(ids(contributions(undefined).pages)).toEqual(['overview']);
  });

  it('shows a point bound to an entry only beside an entry in the plugin scope', () => {
    const owners = [builtin('servers'), builtin('instances')];
    const plugins = [...owners, watcher()];
    const library = contributions(plugins);
    expect(ids(library.actions)).toEqual(['sweep']);
    expect(ids(library.widgets)).toEqual(['status']);
    expect(ids(library.pages)).not.toContain('health');

    const beside = contributions(plugins, smp);
    expect(ids(beside.pages)).toContain('health');
    expect(ids(beside.actions)).toEqual(['scan']);
    expect(ids(beside.widgets)).toEqual([]);

    expect(
      ids(contributions(plugins, { kind: 'server', id: 'other' }).actions),
    ).toEqual([]);
    expect(
      ids(contributions(plugins, { kind: 'instance', id: 'smp' }).actions),
    ).toEqual([]);
    expect(
      ids(
        contributions(
          [...owners, watcher({ entries: { all: true, ids: [] } })],
          { kind: 'server', id: 'other' },
        ).actions,
      ),
    ).toEqual(['scan']);
    expect(
      ids(
        contributions([...owners, watcher({ entries: undefined })], smp)
          .actions,
      ),
    ).toEqual([]);
  });

  it('hides what is bound to a kind whose built-in is off', () => {
    const plugins = [
      builtin('servers', 'disabled'),
      builtin('instances'),
      watcher(),
    ];
    expect(ids(contributions(plugins, smp).actions)).toEqual([]);
  });
});
