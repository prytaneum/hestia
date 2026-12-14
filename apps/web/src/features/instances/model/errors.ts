import { toAppError } from '@/lib/errors';

export function isNotFound(error: unknown): boolean {
  return toAppError(error).code === 'instance.not_found';
}
