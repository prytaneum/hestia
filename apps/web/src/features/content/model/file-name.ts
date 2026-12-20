export function fileNameOf(path: string): string {
  return path.split(/[\\/]/).pop() ?? path;
}
