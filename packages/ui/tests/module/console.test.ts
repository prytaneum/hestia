import { expect, it, vi } from 'vitest';
import { serve } from '../../src/module/runtime';
import {
  forwardConsole,
  LINE_BYTES,
  LINES_PER_SECOND,
} from '../../src/shared/console';
import type { FromWorker } from '../../src/shared/protocol';
import { environment, until } from '../support';

it('forwards a module console capped at 20 lines a second and 2 KiB a line, counting the dropped when their second ends', () => {
  vi.useFakeTimers();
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

  vi.advanceTimersByTime(1000);
  expect(sent.at(-1)).toEqual({
    type: 'console',
    level: 'warn',
    text: '12 console lines dropped',
  });

  at = 1000;
  target.log('later');
  expect(sent.slice(-2)).toEqual([
    { type: 'console', level: 'warn', text: '12 console lines dropped' },
    { type: 'console', level: 'info', text: 'later' },
  ]);

  stop();
  target.log('after');
  expect(sent).toHaveLength(LINES_PER_SECOND + 2);
  vi.useRealTimers();
});

it('holds what the module logs while it loads and sends it once the host starts it', async () => {
  let deliver: (event: unknown) => void = () => {};
  const console = {
    debug: vi.fn(),
    log: vi.fn(),
    info: vi.fn(),
    warn: vi.fn(),
    error: vi.fn(),
  };
  serve(
    {},
    {
      console,
      addEventListener: (_, listener) => {
        deliver = listener as (event: unknown) => void;
      },
    },
  );
  console.log('while loading');

  const { port1, port2 } = new MessageChannel();
  const heard: FromWorker[] = [];
  port1.onmessage = ({ data }) => heard.push(data);
  deliver({ data: { type: 'start', environment }, ports: [port2] });
  await until(() =>
    expect(heard.map((message) => message.type)).toEqual(['hello', 'console']),
  );
  expect(heard[1]).toMatchObject({ level: 'info', text: 'while loading' });
  port1.close();
});
