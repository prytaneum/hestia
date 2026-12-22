import type { Instance } from '@/api/instance';
import { Skeleton } from '@/components/ui/skeleton';

import { instanceHost } from '../model/host';
import { fileKinds } from '../model/kinds';
import { useContentKinds } from '../queries/files';
import { ContentList } from './installed-list';

export function ContentTab({ instance }: { instance: Instance }) {
  const supported = useContentKinds(instance.id).data;
  if (!supported) return <Skeleton className="h-40" />;
  return (
    <ContentList
      host={instanceHost(instance)}
      folders={fileKinds(supported).map((kind) => ({ kind }))}
    />
  );
}
