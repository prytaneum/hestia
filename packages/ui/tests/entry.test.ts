import { expect, it } from 'vitest';

const documentOf = () => (globalThis as { document?: unknown }).document;

it('the host entry installs no DOM globals, the module entry does', async () => {
  await import('../src/host');
  expect(documentOf()).toBeUndefined();

  await import('../src/index');
  expect(documentOf()).toBeDefined();
});
