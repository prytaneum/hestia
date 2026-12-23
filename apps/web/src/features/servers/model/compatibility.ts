import type { CheckedContent } from '@/api/server';

const SEVERITY: CheckedContent['state'][] = [
  'unsupported',
  'outdated',
  'unknown',
];

export function contentIssues(content: CheckedContent[]): CheckedContent[] {
  return SEVERITY.flatMap((severity) =>
    content.filter(({ state }) => state === severity),
  );
}

export function losesModdedBlocks(content: CheckedContent[]): boolean {
  return content.some(
    ({ kind, state }) => kind === 'mod' && state === 'unsupported',
  );
}
