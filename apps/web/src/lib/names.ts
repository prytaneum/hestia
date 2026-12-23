import { m } from '@/paraglide/messages.js';

const MAX_NAME = 64;

export function nameKey(name: string): string {
  return name.trim().toLowerCase();
}

export function nameKeys(items: readonly { name: string }[]): Set<string> {
  return new Set(items.map(({ name }) => nameKey(name)));
}

export function copyName(name: string, taken: ReadonlySet<string>): string {
  return freeName(name, taken, (base, count) =>
    count === 1
      ? m['app.name.copy']({ name: base })
      : m['app.name.copy_numbered']({ name: base, count: String(count) }),
  );
}

export function unusedName(name: string, taken: ReadonlySet<string>): string {
  return freeName(name, taken, (base, count) =>
    count === 1 ? base : `${base} ${count}`,
  );
}

function freeName(
  name: string,
  taken: ReadonlySet<string>,
  render: (base: string, count: number) => string,
): string {
  let count = 1;
  let free = fit(name, (base) => render(base, count));
  while (taken.has(nameKey(free))) {
    count += 1;
    free = fit(name, (base) => render(base, count));
  }
  return free;
}

function fit(name: string, render: (base: string) => string): string {
  const excess = render(name).length - MAX_NAME;
  return excess > 0 ? render(name.slice(0, -excess).trim()) : render(name);
}
