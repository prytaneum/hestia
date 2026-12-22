import { toAppError } from '@/lib/errors';

export function isGone(error: unknown): boolean {
  return toAppError(error).code === 'server.unknown_server';
}

const PORT_ERRORS = ['server.port_in_use', 'server.port_taken'];

export function isPortConflict(error: unknown): boolean {
  return PORT_ERRORS.includes(toAppError(error).code);
}
