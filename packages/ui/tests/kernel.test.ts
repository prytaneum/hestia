import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { expect, it } from 'vitest';
import { TAGS } from '../src/shared/error';
import { KERNEL_VERSION } from '../src/shared/version';

const WIT = join(import.meta.dirname, '..', '..', '..', 'crates', 'sdk', 'wit');
const read = (...path: string[]) => readFileSync(join(WIT, ...path), 'utf8');

it('names the kernel version and the plugin-error cases of the WIT it is built for', () => {
  expect(/^hestia:kernel (\S+) /m.exec(read('snapshot.txt'))?.[1]).toBe(
    KERNEL_VERSION,
  );

  const block = /variant plugin-error \{([^}]*)\}/.exec(
    read('kernel', 'types.wit'),
  )?.[1];
  const cases = (block ?? '')
    .split('\n')
    .map((line) => line.trim())
    .filter((line) => line !== '' && !line.startsWith('///'))
    .map((line) => /^[a-z-]+/.exec(line)?.[0]);
  expect(cases).toEqual([...TAGS]);
});
