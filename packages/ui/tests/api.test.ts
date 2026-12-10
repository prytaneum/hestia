import { expect, it } from 'vitest';
import '#/api/servers/server-read';
import { hello } from '#/shared/hello';
import { usedPackages } from '#/wire/client';

it('adds the package of every API module it loads to the hello, beside the kernel', () => {
  expect(hello(usedPackages())).toEqual({
    ui: '0.1.0',
    packages: { 'hestia:kernel': '0.1.0', 'hestia:servers': '0.1.0' },
  });
});
