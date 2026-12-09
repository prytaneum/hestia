import { expect, it } from 'vitest';
import { devCsp } from '../../build/dev-csp';

it('reads the desktop devCsp for the dev server, which holds a Frame page to the plugin scheme', () => {
  const frames = devCsp()
    .split(';')
    .find((directive) => directive.trim().startsWith('frame-src '));
  expect(frames?.trim().split(/\s+/).slice(1)).toEqual([
    'hestia-plugin:',
    'http://hestia-plugin.localhost',
  ]);
});
