import { expect, it } from 'vitest';
import { isContentUrl } from '@/queries/content';

it.each([
  ['https://modrinth.com/mod/sodium', true],
  ['  http://example.com/x  ', true],
  ['sodium', false],
  ['modrinth.com/mod/sodium', false],
  ['https://example.com/a b', false],
])('reads %j as a pasted link: %s', (text, link) => {
  expect(isContentUrl(text)).toBe(link);
});
