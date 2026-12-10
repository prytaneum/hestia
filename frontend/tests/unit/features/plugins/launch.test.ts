import { afterEach, describe, expect, it, vi } from 'vitest';
import { IframeHost } from '@/features/plugins/frame/iframe-host';
import { launchFrame } from '@/features/plugins/frame/launch';

const uiBundle = vi.hoisted(() => vi.fn());

vi.mock('@/api', () => ({ plugin: { uiBundle } }));
vi.mock('@/paraglide/runtime.js', () => ({ getLocale: () => 'ar' }));
vi.mock('@tauri-apps/api/core', () => ({
  convertFileSrc: (path: string, scheme: string) =>
    `${scheme}://localhost/${path}`,
}));
vi.mock('@/lib/log', () => ({
  logger: () => ({ warn: vi.fn(), info: vi.fn(), debug: vi.fn() }),
}));

const digest = 'ab'.repeat(32);
const bundle = {
  digest,
  messages: { locale: 'ar', messages: { greeting: 'مرحبا' } },
  fallback: { locale: 'en', messages: { greeting: 'Hello' } },
};

const handlers = { onPause: async () => {} };

function answerLater() {
  let answer = () => {};
  uiBundle.mockReturnValue(
    new Promise((resolve) => {
      answer = () => resolve(bundle);
    }),
  );
  return () => answer();
}

afterEach(() => {
  document.body.replaceChildren();
  uiBundle.mockReset();
  vi.restoreAllMocks();
});

describe('launchFrame', () => {
  it('starts the frame once the bundle answers, at its digest, and hands it the environment', async () => {
    const post = vi.spyOn(IframeHost.prototype, 'post');
    const answer = answerLater();
    const frame = launchFrame('tour');
    frame.watchdog.start(handlers);

    expect(uiBundle).toHaveBeenCalledWith('tour', 'ar');
    expect(document.querySelector('iframe')).toBeNull();

    answer();
    await vi.waitFor(() =>
      expect(document.querySelectorAll('iframe')).toHaveLength(1),
    );
    expect(document.querySelector('iframe')?.src).toContain(`/tour/${digest}/`);
    expect(post).toHaveBeenCalledWith({
      type: 'environment',
      environment: {
        appearance: 'light',
        locale: 'ar',
        direction: 'rtl',
        messages: { greeting: 'مرحبا' },
        fallback: { locale: 'en', messages: { greeting: 'Hello' } },
      },
    });

    frame.close();
    expect(document.querySelector('iframe')).toBeNull();
  });

  it('starts nothing when it is closed before the bundle answers', async () => {
    const post = vi.spyOn(IframeHost.prototype, 'post');
    const answer = answerLater();
    const frame = launchFrame('tour');
    frame.watchdog.start(handlers);

    frame.close();
    answer();
    await vi.waitFor(() => expect(post).toHaveBeenCalled());

    frame.watchdog.start(handlers);
    expect(document.querySelector('iframe')).toBeNull();
    expect(frame.watchdog.phase).toBe('stopped');
  });
});
