import { HestiaError } from '@/api';

export function requiredDependents(error: unknown): string[] | undefined {
  return error instanceof HestiaError && error.info?.kind === 'plugin_required'
    ? error.info.dependents
    : undefined;
}
