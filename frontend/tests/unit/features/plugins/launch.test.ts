import { afterEach, describe, expect, it, vi } from 'vitest';
import { launchFrame } from '@/features/plugins/launch';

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

afterEach(() => {
  document.body.replaceChildren();
  uiBundle.mockReset();
});

describe('launchFrame', () => {
  it('resolves what the frame is started with, and starts nothing itself', async () => {
    const digest = 'ab'.repeat(32);
    uiBundle.mockResolvedValue({
      digest,
      messages: { locale: 'ar', messages: { greeting: 'مرحبا' } },
      fallback: { locale: 'en', messages: { greeting: 'Hello' } },
    });

    const { host, ready } = launchFrame('tour');
    const launch = await ready;

    expect(uiBundle).toHaveBeenCalledWith('tour', 'ar');
    expect(launch).toEqual({
      digest,
      environment: {
        appearance: 'light',
        locale: 'ar',
        direction: 'rtl',
        messages: { greeting: 'مرحبا' },
        fallback: { locale: 'en', messages: { greeting: 'Hello' } },
      },
    });
    expect(document.querySelector('iframe')).toBeNull();

    host.start('tour', launch.digest);
    expect(document.querySelectorAll('iframe')).toHaveLength(1);
    host.terminate();
    expect(document.querySelector('iframe')).toBeNull();
  });

  it('leaves the caller a rejection when the daemon names no bundle', async () => {
    uiBundle.mockRejectedValue(new Error('plugin_disabled'));

    const { ready } = launchFrame('tour');

    await expect(ready).rejects.toThrow('plugin_disabled');
    expect(document.querySelector('iframe')).toBeNull();
  });
});
