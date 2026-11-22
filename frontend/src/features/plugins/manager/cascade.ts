import { HestiaError } from '@/api';

/**
 * The enabled plugins a disable would also turn off, named by the daemon's
 * `plugin_required` refusal (its transitive list); undefined for any other error.
 */
export function requiredDependents(error: unknown): string[] | undefined {
  return error instanceof HestiaError && error.info?.kind === 'plugin_required'
    ? error.info.dependents
    : undefined;
}
