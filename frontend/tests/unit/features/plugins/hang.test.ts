import { afterEach, describe, expect, it, vi } from 'vitest';
import {
  BEAT_MS,
  holdFrame,
  recoverHungFrames,
} from '@/features/plugins/frame/hang';

const api = vi.hoisted(() => ({
  frameShown: vi.fn(async () => {}),
  frameBeat: vi.fn(async () => {}),
  frameVisible: vi.fn(async () => {}),
  hungFrames: vi.fn(async (): Promise<string[]> => []),
  uiBundle: vi.fn(async () => ({ digest: 'ab'.repeat(32) })),
  setUiState: vi.fn(async () => ({})),
  invalidateQueries: vi.fn(async () => {}),
}));

vi.mock('@/api', () => ({
  system: {
    frameShown: api.frameShown,
    frameBeat: api.frameBeat,
    frameVisible: api.frameVisible,
    hungFrames: api.hungFrames,
  },
  plugin: { uiBundle: api.uiBundle, setUiState: api.setUiState },
}));
vi.mock('@/queries/core/client', () => ({
  queryClient: { invalidateQueries: api.invalidateQueries },
}));
vi.mock('@/paraglide/runtime.js', () => ({ getLocale: () => 'en' }));
vi.mock('@/lib/log', () => ({
  logger: () => ({ warn: vi.fn(), info: vi.fn(), debug: vi.fn() }),
}));

afterEach(() => {
  vi.useRealTimers();
  for (const mock of Object.values(api)) mock.mockClear();
});

describe('the heartbeat of a shown Frame page', () => {
  it('names the plugins shown, beats while one is, and stops with the last', () => {
    vi.useFakeTimers();
    const first = holdFrame('tour');
    const second = holdFrame('tour');
    const other = holdFrame('map');
    expect(api.frameShown).toHaveBeenLastCalledWith(['tour', 'map']);

    vi.advanceTimersByTime(BEAT_MS * 2);
    expect(api.frameBeat).toHaveBeenCalledTimes(2);

    first();
    other();
    expect(api.frameShown).toHaveBeenLastCalledWith(['tour']);
    second();
    expect(api.frameShown).toHaveBeenLastCalledWith([]);

    api.frameBeat.mockClear();
    vi.advanceTimersByTime(BEAT_MS * 3);
    expect(api.frameBeat).not.toHaveBeenCalled();
  });
});

describe('a hidden document', () => {
  const hide = (hidden: boolean) => {
    Object.defineProperty(document, 'hidden', { configurable: true, value: hidden });
    document.dispatchEvent(new Event('visibilitychange'));
  };

  afterEach(() => hide(false));

  it('tells the shell while a page is shown, and stops when none is', () => {
    const release = holdFrame('tour');
    expect(api.frameVisible).toHaveBeenLastCalledWith(true);

    hide(true);
    expect(api.frameVisible).toHaveBeenLastCalledWith(false);
    hide(false);
    expect(api.frameVisible).toHaveBeenLastCalledWith(true);

    release();
    api.frameVisible.mockClear();
    hide(true);
    expect(api.frameVisible).not.toHaveBeenCalled();
  });
});

describe('the page the shell reloaded', () => {
  it('pauses each plugin whose Frame hung, and only those', async () => {
    api.hungFrames.mockResolvedValueOnce(['tour', 'map']);
    await recoverHungFrames();

    expect(api.setUiState.mock.calls).toEqual([
      ['tour', { paused: true }],
      ['map', { paused: true }],
    ]);
    expect(api.invalidateQueries).toHaveBeenCalledTimes(2);
  });

  it('does nothing when the shell names no plugin', async () => {
    await recoverHungFrames();

    expect(api.setUiState).not.toHaveBeenCalled();
  });
});
