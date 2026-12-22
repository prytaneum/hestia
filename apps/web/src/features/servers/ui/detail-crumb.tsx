import { useServer } from '../queries/servers';

export function ServerCrumb({ params }: { params: Record<string, string> }) {
  const server = useServer({ remote: params.remote, id: params.serverId });
  return server.data?.name ?? null;
}
