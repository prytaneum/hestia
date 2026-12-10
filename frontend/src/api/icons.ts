import { convertFileSrc } from '@tauri-apps/api/core';
import { invokeCommand } from './core/ipc';
import type { EntryIcon } from './types/entry';

export async function allowed<T extends { icon?: EntryIcon }>(
  entries: T[],
): Promise<T[]> {
  const paths = entries.flatMap((entry) =>
    entry.icon ? [entry.icon.path] : [],
  );
  if (paths.length > 0) await invokeCommand('icons_allow', { paths });
  return entries;
}

export function url(icon: EntryIcon): string {
  return `${convertFileSrc(icon.path)}?v=${icon.revision}`;
}

export function withUrl<T extends { icon?: EntryIcon }>(
  entry: T,
): T & { iconUrl?: string } {
  return { ...entry, iconUrl: entry.icon && url(entry.icon) };
}
