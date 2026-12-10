import { gateWorker, hostHello } from '@hestia/ui/host';
import { expect, it, vi } from 'vitest';
import { servedHello } from '@/features/plugins/frame/daemon';

vi.mock('@/api', async (importOriginal) => ({
  ...(await importOriginal<typeof import('@/api')>()),
  plugin: {
    uiPackages: async () => ({
      'hestia:kernel': '0.1.0',
      'hestia:servers': '0.1.0',
    }),
  },
}));

it('serves the packages the daemon lists, so a module is judged against them', async () => {
  const ours = await servedHello();
  expect(ours).toEqual(
    hostHello({ 'hestia:kernel': '0.1.0', 'hestia:servers': '0.1.0' }),
  );
  const verdict = (packages: Record<string, string>) =>
    gateWorker(ours, () => true).hello({ ui: ours.ui, packages });
  expect(
    verdict({ 'hestia:kernel': '0.1.0', 'hestia:servers': '0.1.0' }),
  ).toEqual({ ok: true });
  expect(
    verdict({ 'hestia:kernel': '0.1.0', 'hestia:content': '0.1.0' }),
  ).toMatchObject({ ok: false });
});
