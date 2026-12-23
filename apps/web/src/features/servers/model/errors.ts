import { toAppError } from '@/lib/errors';

export function isGone(error: unknown): boolean {
  return toAppError(error).code === 'server.unknown_server';
}

export function isNoServer(error: unknown): boolean {
  return toAppError(error).code === 'client.no_server';
}

export function isCopyInterrupted(error: unknown): boolean {
  return toAppError(error).code === 'server.copy_interrupted';
}

const PORT_ERRORS = ['server.port_in_use', 'server.port_taken'];

export function isPortConflict(error: unknown): boolean {
  return PORT_ERRORS.includes(toAppError(error).code);
}
