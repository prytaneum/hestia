import type { ThemeEntry, ThemeMode } from '../registry';

export const SYSTEM = 'system';
export const DEFAULT_PREFERENCE = 'dark';

export function resolveTheme(
  preference: string,
  prefersDark: boolean,
  available: readonly ThemeEntry[],
): ThemeEntry | undefined {
  const mode: ThemeMode = prefersDark ? 'dark' : 'light';
  const id = preference === SYSTEM ? mode : preference;
  return (
    available.find((theme) => theme.id === id) ??
    available.find((theme) => theme.id === DEFAULT_PREFERENCE)
  );
}
