import { expect, it, vi } from 'vitest';
import { onServerChanged } from '#/api/servers/on-server-changed';
import { list } from '#/api/servers/server-read';
import { accept, hello } from '#/hello';
import { bind, usedPackages } from '#/wire/client';

it('adds the package of every API module it loads to the hello, beside the kernel', () => {
  expect(hello(usedPackages())).toEqual({
    ui: '0.1.0',
    packages: { 'hestia:kernel': '0.1.0', 'hestia:servers': '0.1.0' },
  });
});

it('is refused by a host whose own table lacks the package or serves another line', () => {
  const built = hello(usedPackages());
  expect(accept(built, hello({ 'hestia:servers': '0.1.0' })).ok).toBe(true);
  const none = accept(built, hello());
  expect(none).toMatchObject({ ok: false });
  expect(none.ok === false && none.reason).toContain('hestia:servers');
  expect(accept(built, hello({ 'hestia:servers': '0.2.0' })).ok).toBe(false);
});

it('calls a generated function with wire arguments and subscribes to a generated topic', async () => {
  const stop = vi.fn();
  let deliver: (event: unknown) => void = () => {};
  const call = vi.fn(async () => []);
  bind({
    call,
    subscribe: (name, fn) => {
      expect(name).toBe('hestia:servers/on-server-changed');
      deliver = fn;
      return stop;
    },
    request: vi.fn(),
    run: vi.fn(),
  });

  await expect(list()).resolves.toEqual([]);
  expect(call).toHaveBeenCalledWith('hestia:servers/server-read', 'list', []);

  const heard: unknown[] = [];
  const unsubscribe = onServerChanged((event) => heard.push(event));
  deliver({ server: 'alpha' });
  expect(heard).toEqual([{ server: 'alpha' }]);
  unsubscribe();
  expect(stop).toHaveBeenCalled();
  bind(undefined);
});
