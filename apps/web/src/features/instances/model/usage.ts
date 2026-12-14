const SAMPLE_INTERVAL_MS = 1000;
const MIB = 1024 * 1024;

export const USAGE_CAPACITY = 120;
export const USAGE_WINDOW_MS = USAGE_CAPACITY * SAMPLE_INTERVAL_MS;

export function memoryLimit(memoryMax: number | null): number | undefined {
  return memoryMax === null ? undefined : memoryMax * MIB;
}
