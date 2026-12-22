import type { ServerRef } from '@/api/server';

export function serverKey({ remote, id }: ServerRef): string {
  return `${remote}/${id}`;
}

export function sameServer(a: ServerRef, b: ServerRef): boolean {
  return a.id === b.id && a.remote === b.remote;
}
