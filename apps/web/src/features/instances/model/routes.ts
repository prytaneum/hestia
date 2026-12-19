export const DEFAULT_TAB = 'overview';

export function tabParam(value: unknown): string | undefined {
  return typeof value === 'string' && value !== DEFAULT_TAB ? value : undefined;
}
