import { open, save } from '@tauri-apps/plugin-dialog';

import type { ContentKind } from './types';

const CONTENT_EXTENSIONS = ['jar', 'zip'];
const PACK_EXTENSIONS = ['mcpack', 'mcaddon'];

export const contentExtensions = (accepts: ContentKind[]) =>
  accepts.includes('behavior_pack')
    ? [...CONTENT_EXTENSIONS, ...PACK_EXTENSIONS]
    : CONTENT_EXTENSIONS;

const named = (name: string, extensions?: string[]) =>
  extensions && [{ name, extensions }];

async function pickOne(
  name: string,
  extensions?: string[],
): Promise<string | null> {
  const selection = await open({
    multiple: false,
    directory: false,
    filters: named(name, extensions),
  });
  return typeof selection === 'string' ? selection : null;
}

async function pickMany(
  name: string,
  extensions?: string[],
): Promise<string[]> {
  const selection = await open({
    multiple: true,
    directory: false,
    filters: named(name, extensions),
  });
  if (Array.isArray(selection)) return selection;
  return typeof selection === 'string' ? [selection] : [];
}

export const pickContentFiles = (accepts: ContentKind[]) =>
  pickMany('Content', contentExtensions(accepts));

export const pickContentFile = (accepts: ContentKind[]) =>
  pickOne('Content', contentExtensions(accepts));

export const pickWorldFile = () => pickOne('World', ['mcworld']);

export const pickFiles = () => pickMany('Files');

export const IMAGE_EXTENSIONS = ['png', 'jpg', 'jpeg', 'webp', 'gif'];

export const pickImage = () => pickOne('Images', IMAGE_EXTENSIONS);

export const BASE_ARCHIVE_EXTENSIONS = ['hestia', 'zip'];

export async function pickInstanceArchive(
  extensions: string[],
): Promise<string[]> {
  const path = await pickOne('Instance archives', extensions);
  return path ? [path] : [];
}

export const pickPackFile = (extensions: string[]) =>
  pickOne('Modpacks', extensions);

export async function pickFolder(): Promise<string | null> {
  const selection = await open({ multiple: false, directory: true });
  return typeof selection === 'string' ? selection : null;
}

export function pickExportPath(
  suggestedName: string,
  extension: string,
): Promise<string | null> {
  return save({
    defaultPath: suggestedName,
    filters: [{ name: 'Archive', extensions: [extension] }],
  });
}
