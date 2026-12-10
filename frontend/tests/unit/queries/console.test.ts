import { describe, expect, it } from 'vitest';
import type { ProcessLogLine } from '@/api';
import { type ConsoleEntry, interleaveConsole } from '@/queries/console';

const line = (text: string, offset: number): ProcessLogLine => ({
  stream: 'stdout',
  line: text,
  offset,
});

const echo = (text: string, after: ProcessLogLine | null): ConsoleEntry => ({
  kind: 'echo',
  text,
  after,
});

const a = line('a', 0);
const b = line('b', 2);
const c = line('c', 4);
const aAgain = line('a', 6);
const replaced = line('fresh', 0);

const one = echo('» one', a);
const two = echo('» two', a);
const early = echo('» early', null);
const onB = echo('» on b', b);
const onGone = echo('» on gone', line('gone', 99));

type Row = ProcessLogLine | ConsoleEntry;

describe('interleaving console entries with the log', () => {
  it.each<[string, ProcessLogLine[], ConsoleEntry[], Row[]]>([
    ['follows its line, in send order', [a, b], [one, two], [a, one, two, b]],
    ['leads when sent into an empty log', [a], [early], [early, a]],
    ['goes once its line left the buffer', [b, c], [one], [b, c]],
    ['goes once the log was replaced', [replaced], [one], [replaced]],
    [
      'never lands before an earlier one',
      [a, b, c],
      [onB, onGone],
      [a, b, onB, onGone, c],
    ],
    ['is not moved by a repeated line', [a, b, aAgain], [one], [a, one, b, aAgain]],
  ])('an entry %s', (_, lines, entries, merged) => {
    expect(interleaveConsole(lines, entries)).toEqual(merged);
  });
});
