import type { ReactNode } from 'react';

export function Highlighted({ text, query }: { text: string; query: string }) {
  const needle = query.trim().toLowerCase();
  if (!needle) return text;
  const haystack = text.toLowerCase();
  const parts: ReactNode[] = [];
  let end = 0;
  let start = haystack.indexOf(needle);
  while (start !== -1) {
    const next = start + needle.length;
    parts.push(
      text.slice(end, start),
      <mark key={start} className="bg-ember/35 text-inherit">
        {text.slice(start, next)}
      </mark>,
    );
    end = next;
    start = haystack.indexOf(needle, end);
  }
  return [...parts, text.slice(end)];
}
