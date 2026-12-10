import { m } from '@/paraglide/messages.js';

/**
 * For keys composed at runtime, so the compiler cannot check them: an unknown one is absent. The
 * message test must list each composed prefix.
 */
export const msg = m as unknown as Record<
  string,
  (params?: Record<string, unknown>) => string
>;
