const MIB = 1024 * 1024;
const DEFAULT_MB = 2048;
const FALLBACK_TOTAL_MB = 16_384;

export const MEMORY_STEP_MB = 512;
export const MEMORY_MIN_MB = 1024;

export function memoryBytes(megabytes: number): number {
  return megabytes * MIB;
}

export function memoryCeiling(totalBytes: number | undefined): number {
  const total = totalBytes ? totalBytes / MIB : FALLBACK_TOTAL_MB;
  return Math.max(
    MEMORY_MIN_MB,
    Math.floor(total / MEMORY_STEP_MB) * MEMORY_STEP_MB,
  );
}

export function clampMemory(megabytes: number | null, ceiling: number): number {
  return Math.min(megabytes ?? DEFAULT_MB, ceiling);
}
