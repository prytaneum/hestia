import { act, screen, waitFor } from '@testing-library/react';
import { userEvent } from '@testing-library/user-event';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { PluginInfo, PluginUiState } from '@/api';
import {
  ContributedPage,
  PluginFrames,
  PluginWidgets,
} from '@/features/plugins';
import { Frame } from '@/features/plugins/frame';
import { Frames } from '@/features/plugins/frames';
import { forgetKills, Watchdog } from '@/features/plugins/watchdog';
import { channels } from '@/mock/channels';
import { m } from '@/paraglide/messages.js';
import { queryClient } from '@/queries/client';
import { keys } from '@/queries/keys';
import { renderWithProviders, resetQueryCache } from '../../../support';
import { type FakeFrame, fakeFrame } from '../../../support/frame';

const plugin = (id: string, patch: Partial<PluginInfo> = {}): PluginInfo => ({
  id,
  name: id.toUpperCase(),
  kind: 'wasm',
  source: 'repository',
  version: '1.0.0',
  state: 'enabled',
  requires: [],
  commands: [],
  optional: [],
  hasIcon: false,
  hasReadme: false,
  contributes: {
    pages: [{ id: 'home', title: 'Home', slot: 'nav' }],
    actions: [],
    widgets: [{ id: 'card', title: `${id} card`, target: 'library' }],
  },
  entries: { all: true, ids: [] },
  ...patch,
});

let list: PluginInfo[] = [];
let states: Record<string, PluginUiState> = {};
let bundles: Record<string, string> = {};
let hosts: { plugin: string; host: FakeFrame; digest: string }[] = [];

function pool() {
  return new Frames((id) => {
    const host = fakeFrame();
    const watchdog = new Watchdog(host, id);
    const digest = bundles[id] ?? 'v1';
    watchdog.bind(digest);
    hosts.push({ plugin: id, host, digest });
    return new Frame(host, watchdog);
  });
}

const refreshList = () =>
  act(() => queryClient.invalidateQueries({ queryKey: keys.plugins.all }));

const hostOf = (id: string) => hosts.filter((made) => made.plugin === id);

const ids = (count: number) =>
  Array.from({ length: count }, (_, n) => `plugin-${n + 1}`);

beforeEach(() => {
  list = [];
  states = {};
  bundles = {};
  hosts = [];
  vi.spyOn(channels, 'plugin.list').mockImplementation(() => list);
  vi.spyOn(channels, 'plugin.ui.state').mockImplementation(
    ({ id = '' }) => states[id] ?? { paused: false, keepLive: [] },
  );
  vi.spyOn(channels, 'plugin.ui.set-state').mockImplementation(
    ({ id = '', ...change }) => {
      states[id] = {
        ...(states[id] ?? { paused: false, keepLive: [] }),
        ...change,
      };
      return states[id];
    },
  );
  channels['plugin.ui.bundle'] = ({ plugin: id = '' }) => ({
    digest: bundles[id] ?? 'v1',
    messages: { locale: 'en', messages: {} },
    fallback: { locale: 'en', messages: {} },
  });
});

afterEach(() => {
  vi.restoreAllMocks();
  delete channels['plugin.ui.bundle'];
  for (const id of ['restart-guard', ...ids(8)]) forgetKills(id);
  resetQueryCache();
});

describe('plugin widgets', () => {
  it('start at launch only when marked keep-live, in library order up to the cap, and the rest wait for a click that never evicts a visible page', async () => {
    const names = ids(8);
    list = names.map((id) => plugin(id));
    states = Object.fromEntries(
      names.map((id) => [id, { paused: false, keepLive: ['card'] }]),
    );
    const frames = pool();
    renderWithProviders(
      <PluginFrames frames={frames}>
        <PluginWidgets />
      </PluginFrames>,
      { route: true },
    );

    await waitFor(() => expect(frames.plugins()).toEqual(names.slice(0, 6)));
    const waiting = await screen.findAllByText(m['plugin.widget.limit']());
    expect(waiting).toHaveLength(2);

    await userEvent.click(screen.getAllByText(m['plugin.widget.show']())[0]);
    expect(await screen.findByText(m['plugin.ui.blocked']())).toBeDefined();
    expect(frames.plugins()).toEqual(names.slice(0, 6));
  });

  it('draw a placeholder that starts nothing until activated, and keep-live is written to the plugin\'s UI state', async () => {
    list = [plugin('plugin-1')];
    const frames = pool();
    renderWithProviders(
      <PluginFrames frames={frames}>
        <PluginWidgets />
      </PluginFrames>,
      { route: true },
    );

    const keep = await screen.findByRole('switch', {
      name: m['plugin.widget.keep'](),
    });
    expect(frames.plugins()).toEqual([]);

    await userEvent.click(keep);
    await waitFor(() => expect(states['plugin-1']?.keepLive).toEqual(['card']));
    await waitFor(() => expect(frames.plugins()).toEqual(['plugin-1']));
  });
});

describe('a mounted plugin page', () => {
  it('closes with its plugin when it is turned off and draws again on a fresh frame of an update', async () => {
    list = [plugin('restart-guard')];
    const frames = pool();
    renderWithProviders(
      <PluginFrames frames={frames}>
        <ContributedPage plugin="restart-guard" page="home" />
      </PluginFrames>,
      { route: true },
    );
    await waitFor(() => expect(hostOf('restart-guard')).toHaveLength(1));
    const [first] = hostOf('restart-guard');
    await waitFor(() => expect(first.host.started).toHaveLength(1));
    await waitFor(() =>
      expect(first.host.posted.some((sent) => sent.type === 'render')).toBe(
        true,
      ),
    );

    bundles['restart-guard'] = 'v2';
    list = [plugin('restart-guard', { version: '1.1.0' })];
    await refreshList();

    await waitFor(() => expect(hostOf('restart-guard')).toHaveLength(2));
    const [, second] = hostOf('restart-guard');
    expect(first.host.terminated).toBe(true);
    await waitFor(() =>
      expect(second.host.started).toEqual([
        { plugin: 'restart-guard', digest: 'v2' },
      ]),
    );
    await waitFor(() =>
      expect(second.host.posted.some((sent) => sent.type === 'render')).toBe(
        true,
      ),
    );

    list = [plugin('restart-guard', { version: '1.1.0', state: 'disabled' })];
    await refreshList();

    expect(
      await screen.findByText(m['plugin.page.off']({ plugin: 'RESTART-GUARD' })),
    ).toBeDefined();
    expect(second.host.terminated).toBe(true);
    expect(frames.plugins()).toEqual([]);
  });

  it('runs no worker while the plugin is paused, and starts one when it is resumed', async () => {
    list = [plugin('restart-guard')];
    states['restart-guard'] = { paused: true, keepLive: [] };
    const frames = pool();
    renderWithProviders(
      <PluginFrames frames={frames}>
        <ContributedPage plugin="restart-guard" page="home" />
      </PluginFrames>,
      { route: true },
    );

    const resume = await screen.findByRole('button', {
      name: m['plugin.ui.resume'](),
    });
    expect(hostOf('restart-guard')[0].host.started).toHaveLength(0);

    await userEvent.click(resume);
    await waitFor(() =>
      expect(hostOf('restart-guard')[0].host.started).toHaveLength(1),
    );
  });

  it('closes the frame of an entry point whose scope shrank when nothing of the plugin is left in view', async () => {
    const scoped = (ids: string[]) =>
      plugin('plugin-1', {
        entries: { all: false, ids },
        contributes: {
          pages: [],
          actions: [],
          widgets: [{ id: 'card', title: 'card', target: 'server' }],
        },
      });
    const servers = plugin('servers', {
      kind: 'builtin',
      contributes: { pages: [], actions: [], widgets: [] },
    });
    list = [servers, scoped(['smp'])];
    const frames = pool();
    renderWithProviders(
      <PluginFrames frames={frames}>
        <PluginWidgets entry={{ kind: 'server', id: 'smp' }} />
      </PluginFrames>,
      { route: true },
    );
    await userEvent.click(await screen.findByText(m['plugin.widget.show']()));
    await waitFor(() => expect(frames.plugins()).toEqual(['plugin-1']));

    list = [servers, scoped([])];
    await refreshList();

    await waitFor(() => expect(frames.plugins()).toEqual([]));
    expect(screen.queryByText(m['plugin.widget.show']())).toBeNull();
  });
});
