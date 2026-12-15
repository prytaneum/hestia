import { useInstance } from '../queries/instances';

export function InstanceCrumb({ params }: { params: Record<string, string> }) {
  const instance = useInstance(params.instanceId);
  return instance.data?.name ?? null;
}
