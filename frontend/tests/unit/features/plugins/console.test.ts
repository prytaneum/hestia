import { LINE_BYTES } from '@hestia/ui/host';
import { afterEach, expect, it, vi } from 'vitest';
import { liveDaemon } from '@/features/plugins/frame/daemon';
import { queryClient } from '@/queries/core/client';
import { keys } from '@/queries/core/keys';

const uiConsole = vi.hoisted(() => vi.fn(async () => undefined));

vi.mock('@/api', async (importOriginal) => ({
  ...(await importOriginal<typeof import('@/api')>()),
  plugin: { uiConsole },
}));

afterEach(() => {
  queryClient.clear();
  uiConsole.mockClear();
});

it('forwards a module console line to the daemon only in developer mode, clipped to 2 KiB', async () => {
  const key = keys.config.value('plugins.developer');

  queryClient.setQueryData(key, false);
  await liveDaemon.console('watcher', 'info', 'quiet');
  expect(uiConsole).not.toHaveBeenCalled();

  queryClient.setQueryData(key, true);
  await liveDaemon.console('watcher', 'warn', 'x'.repeat(LINE_BYTES * 2));
  expect(uiConsole).toHaveBeenCalledWith(
    'watcher',
    'warn',
    'x'.repeat(LINE_BYTES),
  );
});
