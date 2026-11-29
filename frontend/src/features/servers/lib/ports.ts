import type { ServerPort } from '@/api';

export const formatPorts = (ports: ServerPort[]): string =>
  ports.map(({ port, protocol }) => `${port}/${protocol}`).join(', ');
