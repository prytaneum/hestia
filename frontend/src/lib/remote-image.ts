import { convertFileSrc } from '@tauri-apps/api/core';

const SCHEME = 'hestia-image';

export function remoteImage(src: string, source?: string): string;
export function remoteImage(
  src: string | undefined,
  source?: string,
): string | undefined;
export function remoteImage(
  src: string | undefined,
  source?: string,
): string | undefined {
  if (!src?.toLowerCase().startsWith('https://')) return src;
  const origin = source ? `&s=${encodeURIComponent(source)}` : '';
  return `${convertFileSrc('fetch', SCHEME)}?u=${encodeURIComponent(src)}${origin}`;
}

export function listingIcon(repository: string, plugin: string): string {
  return `${convertFileSrc('fetch', SCHEME)}?r=${encodeURIComponent(repository)}&p=${encodeURIComponent(plugin)}`;
}
