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

function pluginParam(src: string) {
  if (src.toLowerCase().startsWith('https://')) return 'u';
  return src.startsWith('assets/') ? 'a' : undefined;
}

/** Without a plugin the daemon would fetch under the open policy, so there is no URL. */
export function pluginImage(plugin: string, src: string): string | undefined {
  const param = pluginParam(src);
  if (!plugin || !param) return undefined;
  return `${convertFileSrc('fetch', SCHEME)}?p=${encodeURIComponent(plugin)}&${param}=${encodeURIComponent(src)}`;
}

export function listingIcon(repository: string, plugin: string): string {
  return `${convertFileSrc('fetch', SCHEME)}?r=${encodeURIComponent(repository)}&p=${encodeURIComponent(plugin)}`;
}
