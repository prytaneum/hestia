import { expect, it, vi } from 'vitest';
import { forwardConsole, LINE_BYTES, LINES_PER_SECOND } from '../src/console';
import type { FromWorker } from '../src/protocol';

it('forwards a module console capped at 20 lines a second and 2 KiB a line, counting the dropped', () => {
  const original = vi.fn();
  const target = {
    debug: original,
    log: original,
    info: original,
    warn: original,
    error: original,
  };
  const sent: FromWorker[] = [];
  let at = 0;
  const stop = forwardConsole(
    target,
    (message) => sent.push(message),
    () => at,
  );

  target.log('hello', { a: 1 });
  target.error('x'.repeat(LINE_BYTES * 2));
  expect(sent[0]).toEqual({
    type: 'console',
    level: 'info',
    text: 'hello {"a":1}',
  });
  expect(sent[1]).toMatchObject({ level: 'error' });
  expect(
    new TextEncoder().encode(String((sent[1] as { text: string }).text)).length,
  ).toBe(LINE_BYTES);

  for (let i = 0; i < 30; i++) target.warn('spam');
  expect(sent).toHaveLength(LINES_PER_SECOND);
  expect(original).toHaveBeenCalledTimes(32);

  at = 1000;
  target.log('later');
  expect(sent.slice(-2)).toEqual([
    { type: 'console', level: 'warn', text: '12 console lines dropped' },
    { type: 'console', level: 'info', text: 'later' },
  ]);

  stop();
  target.log('after');
  expect(sent).toHaveLength(LINES_PER_SECOND + 2);
});
