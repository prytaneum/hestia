import { readdirSync, readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, it } from 'vitest';

const guide = fileURLToPath(
  new URL('../../../docs/plugins/ui.md', import.meta.url),
);
const authors = fileURLToPath(new URL('./author', import.meta.url));

const source = (name: string) =>
  readFileSync(`${authors}/${name}`, 'utf8')
    .split('\n')
    .filter((line) => !line.startsWith('//'))
    .join('\n')
    .trim();

it('shows in the author guide only samples that tsc checks against @hestia/ui', () => {
  const samples = [
    ...readFileSync(guide, 'utf8').matchAll(/```tsx\n([\s\S]*?)```/g),
  ].map(([, code]) => code.trim());
  const checked = readdirSync(authors)
    .filter((name) => name.endsWith('.tsx'))
    .map(source);

  expect(samples.length).toBeGreaterThan(0);
  for (const sample of samples) expect(checked).toContain(sample);
});
