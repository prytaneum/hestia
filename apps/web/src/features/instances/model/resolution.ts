import type { Resolution } from '@/api/instance';

const PATTERN = /^(\d+)\s*[x×]\s*(\d+)$/i;

export function formatResolution(resolution: Resolution | null): string {
  return resolution ? `${resolution.width}×${resolution.height}` : '';
}

export function parseResolution(value: string): Resolution | null | undefined {
  if (!value) return null;
  const match = PATTERN.exec(value);
  if (!match) return undefined;
  const width = Number(match[1]);
  const height = Number(match[2]);
  return width > 0 && height > 0 ? { width, height } : undefined;
}
