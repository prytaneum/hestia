import type { Instance } from '@/api/instance';
import { Skeleton } from '@/components/ui/skeleton';

import { fileKinds } from '../model/kinds';
import { useContentKinds } from '../queries/files';
import { ContentList } from './installed-list';

export function ContentTab({ instance }: { instance: Instance }) {
  const supported = useContentKinds(instance.id).data;
  if (!supported) return <Skeleton className="h-40" />;
  return (
    <ContentList
      instance={instance}
      folders={fileKinds(supported).map((kind) => ({ kind }))}
    />
  );
}
