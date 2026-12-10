import { hostHello } from '@hestia/ui/host';
import { act, screen, waitFor } from '@testing-library/react';
import { userEvent } from '@testing-library/user-event';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { PluginInfo, PluginUiState } from '@/api';
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs';
import {
  ContributedPage,
  PluginActionButtons,
  PluginFrames,
  PluginTabPanels,
  PluginTabTriggers,
  PluginWidgets,
  useEntryTab,
} from '@/features/plugins';
import { Frame } from '@/features/plugins/frame/frame';
import { Frames } from '@/features/plugins/frame/frames';
import {
  forgetKills,
  PING_MS,
  SILENCE_MS,
  Watchdog,
} from '@/features/plugins/frame/watchdog';
import { notify } from '@/lib/notify';
import { channels } from '@/mock/channels';
import { m } from '@/paraglide/messages.js';
import { queryClient } from '@/queries/core/client';
import { keys } from '@/queries/core/keys';
import { usePlugins } from '@/queries/plugin';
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
let hosts: {
  plugin: string;
  host: FakeFrame;
  digest: string;
  bind: () => void;
  frame: Frame;
}[] = [];
let unbound = false;

function pool() {
  return new Frames((id) => {
    const host = fakeFrame({ strict: true });
    const watchdog = new Watchdog(host, id);
    const digest = bundles[id] ?? 'v1';
    const bind = () => watchdog.bind(digest);
    if (!unbound) bind();
    const frame = new Frame(host, watchdog);
    hosts.push({ plugin: id, host, digest, bind, frame });
    return frame;
  });
}

const rendered = (host: FakeFrame) =>
  host.posted.some((sent) => sent.type === 'render');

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
  unbound = false;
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
    frame: false,
    pages: [],
  });
});

afterEach(() => {
  notify.dismissAll();
  vi.useRealTimers();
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

    act(() => frames.close(names[0]));

    await waitFor(() => expect(frames.plugins()).toContain(names[6]));
    expect(screen.queryByText(m['plugin.ui.blocked']())).toBeNull();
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
    await waitFor(() => expect(rendered(hostOf('restart-guard')[0].host)).toBe(true));
  });

  it('draws a root that was shown before its worker could start', async () => {
    unbound = true;
    list = [plugin('restart-guard')];
    const frames = pool();
    renderWithProviders(
      <PluginFrames frames={frames}>
        <ContributedPage plugin="restart-guard" page="home" />
      </PluginFrames>,
      { route: true },
    );
    await waitFor(() => expect(hostOf('restart-guard')).toHaveLength(1));
    const [made] = hostOf('restart-guard');
    await waitFor(() =>
      expect(made.host.dropped.some((sent) => sent.type === 'render')).toBe(true),
    );
    expect(made.host.started).toHaveLength(0);

    act(() => made.bind());

    await waitFor(() => expect(made.host.started).toHaveLength(1));
    await waitFor(() => expect(rendered(made.host)).toBe(true));
  });

  it('does not count the kills of a plugin that was turned off against it when it is turned on again', async () => {
    vi.useFakeTimers({ toFake: ['setInterval', 'clearInterval', 'Date'] });
    const kill = (host: FakeFrame) => {
      host.loop();
      act(() => vi.advanceTimersByTime(SILENCE_MS + PING_MS));
    };
    const first = fakeFrame();
    const before = new Watchdog(first, 'restart-guard');
    before.bind('v1');
    before.start({ onPause: async () => {} });
    kill(first);
    kill(first);
    before.stop();
    vi.useRealTimers();

    list = [plugin('restart-guard', { state: 'disabled' })];
    function Loaded() {
      const { list: loaded } = usePlugins();
      return loaded ? <p>listed</p> : null;
    }
    renderWithProviders(
      <PluginFrames frames={pool()}>
        <Loaded />
      </PluginFrames>,
      { route: true },
    );
    await screen.findByText('listed');

    vi.useFakeTimers({ toFake: ['setInterval', 'clearInterval', 'Date'] });
    const second = fakeFrame();
    const after = new Watchdog(second, 'restart-guard');
    const onPause = vi.fn(async () => {});
    after.bind('v1');
    after.start({ onPause });
    kill(second);
    after.stop();
    vi.useRealTimers();

    expect(onPause).not.toHaveBeenCalled();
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

  it('shows a turned-off tab and widget for a disabled plugin, and drops both, falling back to Overview, when it is uninstalled', async () => {
    const entry = { kind: 'server', id: 'smp' } as const;
    const tab = 'plugin:plugin-1/panel';
    const tabbed = (state: PluginInfo['state']) =>
      plugin('plugin-1', {
        state,
        contributes: {
          pages: [{ id: 'panel', title: 'Panel', slot: 'entry', kind: 'server' }],
          actions: [],
          widgets: [{ id: 'card', title: 'card', target: 'server' }],
        },
      });
    const servers = plugin('servers', {
      kind: 'builtin',
      contributes: { pages: [], actions: [], widgets: [] },
    });
    function Detail() {
      return (
        <>
          <Tabs value={useEntryTab(entry, tab)}>
            <TabsList>
              <TabsTrigger value="overview">Overview</TabsTrigger>
              <PluginTabTriggers entry={entry} />
            </TabsList>
            <TabsContent value="overview">Overview body</TabsContent>
            <PluginTabPanels entry={entry} />
          </Tabs>
          <PluginWidgets entry={entry} />
        </>
      );
    }
    list = [servers, tabbed('enabled')];
    renderWithProviders(
      <PluginFrames frames={pool()}>
        <Detail />
      </PluginFrames>,
      { route: true },
    );
    await screen.findByRole('tab', { name: 'Panel' });
    const off = m['plugin.page.off']({ plugin: 'PLUGIN-1' });
    expect(screen.queryByText(off)).toBeNull();

    list = [servers, tabbed('disabled')];
    await refreshList();

    expect(await screen.findAllByText(off)).toHaveLength(2);
    expect(
      screen.getAllByRole('button', { name: m['plugin.disabled.enable']() }),
    ).toHaveLength(2);

    list = [servers];
    await refreshList();

    await waitFor(() => expect(screen.queryByText(off)).toBeNull());
    expect(screen.queryByRole('tab', { name: 'Panel' })).toBeNull();
    expect(screen.getByText('Overview body')).toBeDefined();
  });
});

describe('a plugin action', () => {
  const acting = (patch: Partial<PluginInfo['contributes']['actions'][number]>) =>
    plugin('plugin-1', {
      contributes: {
        pages: [],
        widgets: [],
        actions: [{ id: 'go', title: 'Go', target: 'library', ...patch }],
      },
    });

  it.each([
    ['runs the module\'s handler', false, undefined],
    ['fails visibly when the plugin is paused', true, undefined],
    ['fails visibly when its bundle fails after the click', false, 'bundle'],
    ['fails visibly when the plugin is paused after the click', false, 'pause'],
  ] as const)('%s, taking an idle frame\'s slot when the pool is full', async (_, paused, later) => {
    unbound = later === 'bundle';
    const done = !paused && later === undefined;
    const idle = ids(6).slice(1).concat('plugin-7');
    list = [acting({}), ...idle.map((id) => plugin(id, { contributes: { pages: [], actions: [], widgets: [] } }))];
    states['plugin-1'] = { paused, keepLive: [] };
    const frames = pool();
    for (const id of idle) frames.start(id);
    expect(frames.plugins()).toHaveLength(6);
    renderWithProviders(
      <PluginFrames frames={frames}>
        <PluginActionButtons />
      </PluginFrames>,
      { route: true },
    );

    const go = await screen.findByRole('button', { name: 'Go' });
    await waitFor(() =>
      expect(queryClient.getQueryData(keys.plugins.ui('plugin-1'))).toEqual({
        paused,
        keepLive: [],
      }),
    );
    await userEvent.click(go);

    await waitFor(() => expect(frames.plugins()).toContain('plugin-1'));
    expect(frames.plugins()).toHaveLength(6);
    const [made] = hostOf('plugin-1');
    if (done) {
      await waitFor(() => expect(made.host.started).toHaveLength(1));
      made.host.send({ type: 'hello', hello: hostHello() });
      await waitFor(() =>
        expect(made.host.posted).toContainEqual({
          type: 'action',
          call: 0,
          id: 'go',
          entry: null,
        }),
      );
      made.host.send({ type: 'done', call: 0 });
    } else {
      if (later === 'bundle') act(() => made.frame.fail());
      if (later === 'pause') {
        states['plugin-1'] = { paused: true, keepLive: [] };
        await act(() =>
          queryClient.invalidateQueries({ queryKey: keys.plugins.ui('plugin-1') }),
        );
      }
      expect(
        await screen.findByText(
          m['plugin.action.failed']({ plugin: 'PLUGIN-1', action: 'Go' }),
        ),
      ).toBeDefined();
      expect(made.host.posted.some((sent) => sent.type === 'action')).toBe(false);
    }
  });

  it('runs a command of the plugin as a job, without starting its frame', async () => {
    list = [acting({ command: 'sweep' })];
    const run = vi
      .spyOn(channels, 'plugin.run')
      .mockImplementation(() => ({ id: 'job-1' }));
    const frames = pool();
    renderWithProviders(
      <PluginFrames frames={frames}>
        <PluginActionButtons />
      </PluginFrames>,
      { route: true },
    );

    await userEvent.click(await screen.findByRole('button', { name: 'Go' }));

    await waitFor(() => expect(run).toHaveBeenCalled());
    expect(run.mock.calls[0][0]).toMatchObject({
      plugin: 'plugin-1',
      command: 'sweep',
    });
    expect(frames.plugins()).toEqual([]);
  });
});
