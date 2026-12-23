const EDIT_LIMIT = 1024 * 1024;
const GZIP = '.gz';

export interface TextFile {
  text: string;
  crlf: boolean;
  readOnly: boolean;
}

export interface FileMove {
  from: string;
  to: string;
}

export function joinPath(folder: string, name: string): string {
  return folder ? `${folder}/${name}` : name;
}

export function canEdit(size: number): boolean {
  return size <= EDIT_LIMIT;
}

export function parentPath(path: string): string {
  return path.slice(0, Math.max(path.lastIndexOf('/'), 0));
}

export function isWithin(path: string, folder: string): boolean {
  return folder === '' || path === folder || path.startsWith(`${folder}/`);
}

export function rebase(path: string, { from, to }: FileMove): string {
  return isWithin(path, from) ? to + path.slice(from.length) : path;
}

export function outermost<T extends { path: string }>(files: T[]): T[] {
  return files.filter(
    ({ path }) =>
      !files.some((other) => other.path !== path && isWithin(path, other.path)),
  );
}

export function canMoveInto(paths: string[], folder: string): boolean {
  return (
    paths.some((path) => parentPath(path) !== folder) &&
    paths.every((path) => folder === '' || !isWithin(folder, path))
  );
}

export function localFileName(path: string): string {
  return path.slice(
    Math.max(path.lastIndexOf('/'), path.lastIndexOf('\\')) + 1,
  );
}

export function stemLength(name: string): number {
  const dot = name.lastIndexOf('.');
  return dot > 0 ? dot : name.length;
}

export async function decodeFile(
  path: string,
  bytes: ArrayBuffer,
): Promise<TextFile | null> {
  const zipped = path.endsWith(GZIP);
  try {
    const text = new TextDecoder('utf-8', {
      fatal: !zipped,
      ignoreBOM: true,
    }).decode(zipped ? await unzip(bytes) : bytes);
    if (text.includes('\0')) return null;
    return {
      text: text.replaceAll('\r\n', '\n'),
      crlf: text.includes('\r\n'),
      readOnly: zipped,
    };
  } catch {
    return null;
  }
}

export function encodeText(text: string, crlf: boolean): string {
  return crlf ? text.replaceAll('\n', '\r\n') : text;
}

async function unzip(bytes: ArrayBuffer): Promise<ArrayBuffer> {
  const reader = new Blob([bytes])
    .stream()
    .pipeThrough(new DecompressionStream('gzip'))
    .getReader();
  const chunks: Uint8Array<ArrayBuffer>[] = [];
  let size = 0;
  while (size <= EDIT_LIMIT) {
    const { done, value } = await reader.read();
    if (done) break;
    chunks.push(value);
    size += value.length;
  }
  await reader.cancel();
  return new Blob(chunks).arrayBuffer();
}

export function fileName(path: string): string {
  return path.slice(path.lastIndexOf('/') + 1);
}
