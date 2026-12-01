import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { FRAME_LIMIT, Frames, IDLE_MS } from '@/features/plugins/frames';
import { Frame } from '@/features/plugins/frame';
import { SILENCE_MS, Watchdog } from '@/features/plugins/watchdog';
import { type FakeFrame, fakeFrame } from '../../../support/frame';

const MINUTE = 60 * 1000;

function setup() {
  const made = new Map<string, FakeFrame>();
  const frames = new Frames((plugin) => {
    const host = fakeFrame();
    made.set(plugin, host);
    return new Frame(host, new Watchdog(host, plugin));
  });
  const closed: [string, string][] = [];
  frames.onClose((plugin, reason) => closed.push([plugin, reason]));
  return { frames, made, closed };
}

const names = (count: number) =>
  Array.from({ length: count }, (_, n) => `plugin-${n}`);

describe('frame lifecycle', () => {
  beforeEach(() => vi.useFakeTimers());
  afterEach(() => vi.useRealTimers());

  it('creates one frame on first show and removes it five minutes after the last root closes', () => {
    const { frames, made, closed } = setup();

    const first = frames.show('tour', 'page');
    expect(frames.show('tour', 'widget')).toBe(first);
    expect(made.size).toBe(1);

    frames.hide('tour', 'page');
    frames.hide('tour', 'widget');
    vi.advanceTimersByTime(IDLE_MS - 1);
    expect(frames.plugins()).toEqual(['tour']);

    frames.show('tour', 'page');
    vi.advanceTimersByTime(IDLE_MS);
    expect(frames.plugins()).toEqual(['tour']);

    frames.hide('tour', 'page');
    vi.advanceTimersByTime(IDLE_MS);
    expect(frames.plugins()).toEqual([]);
    expect(made.get('tour')?.terminated).toBe(true);
    expect(closed).toEqual([['tour', 'idle']]);
  });

  it('keeps a kept-live frame past the five minutes and times it out once the choice goes', () => {
    const { frames } = setup();
    frames.keepLive(['tour']);
    frames.show('tour', 'widget');
    frames.hide('tour', 'widget');
    vi.advanceTimersByTime(10 * MINUTE);
    expect(frames.plugins()).toEqual(['tour']);

    frames.keepLive([]);
    vi.advanceTimersByTime(IDLE_MS);
    expect(frames.plugins()).toEqual([]);
  });

  it('never closes a frame with a visible root, and answers a placeholder when none can go', () => {
    const { frames, made, closed } = setup();
    for (const plugin of names(FRAME_LIMIT)) frames.show(plugin, 'page');

    expect(frames.show('late', 'page')).toBeNull();
    expect(frames.start('late')).toBeNull();
    expect(closed).toEqual([]);
    expect(frames.plugins()).toHaveLength(FRAME_LIMIT);

    frames.hide('plugin-3', 'page');
    expect(frames.show('late', 'page')?.host).toBe(made.get('late'));
    expect(closed).toEqual([['plugin-3', 'evicted']]);
  });

  it('closes the idle frame shown least recently first, and a kept-live one only after every other', () => {
    const { frames, closed } = setup();
    const [kept, older, newer, ...visible] = names(FRAME_LIMIT);
    frames.keepLive([kept]);
    for (const plugin of [kept, older, newer, ...visible]) {
      frames.show(plugin, 'page');
    }
    for (const plugin of [kept, newer, older]) frames.hide(plugin, 'page');

    frames.show('a', 'page');
    frames.show('b', 'page');
    expect(closed).toEqual([
      [older, 'evicted'],
      [newer, 'evicted'],
    ]);

    frames.show('c', 'page');
    expect(closed.at(-1)).toEqual([kept, 'evicted']);
    expect(frames.show('d', 'page')).toBeNull();
  });

  it('starts kept-live frames at launch in order until the cap and leaves the rest', () => {
    const { frames, closed } = setup();
    const widgets = names(FRAME_LIMIT + 2);
    frames.keepLive(widgets);

    const started = widgets.map((plugin) => frames.start(plugin) !== null);

    expect(started).toEqual(widgets.map((_, n) => n < FRAME_LIMIT));
    expect(closed).toEqual([]);
    vi.advanceTimersByTime(10 * MINUTE);
    expect(frames.plugins()).toEqual(widgets.slice(0, FRAME_LIMIT));
  });

  it('closes a frame on demand and says why', () => {
    const { frames, made, closed } = setup();
    frames.show('tour', 'page');

    frames.close('tour');

    expect(made.get('tour')?.terminated).toBe(true);
    expect(closed).toEqual([['tour', 'closed']]);
  });

  it('stops the watchdog of a frame that closes, so nothing starts the frame again past the cap', () => {
    const { frames, made } = setup();
    const { watchdog } = frames.show('tour', 'page') as Frame;
    watchdog.bind('abc');
    watchdog.start({ onPause: async () => {} });

    frames.close('tour');
    expect(watchdog.phase).toBe('stopped');

    watchdog.start({ onPause: async () => {} });
    vi.advanceTimersByTime(SILENCE_MS * 2);
    expect(made.get('tour')?.started).toHaveLength(1);
    expect(watchdog.phase).toBe('stopped');
  });
});
