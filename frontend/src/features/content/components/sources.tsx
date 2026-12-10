import { useQuery } from '@tanstack/react-query';
import type { ContentKind, ContentSource, Edition } from '@/api';
import type { FilterGroup } from '@/components/controls/filter-menu';
import { Badge } from '@/components/ui/badge';
import { m } from '@/paraglide/messages.js';
import { contentQueries } from '@/queries/content';

export function useSourceOptions(
  kind: ContentKind | undefined,
  value: string,
  edition?: Edition,
) {
  const sources = useQuery(contentQueries.sources());
  const list = (sources.data ?? []).filter(
    (s) =>
      (!kind || s.kinds.includes(kind)) &&
      (!edition || s.editions.includes(edition)),
  );
  const active = list.some((s) => s.id === value) ? value : '';
  const none = sources.isSuccess && sources.data.length === 0;
  return { list, active, none };
}

export function sourceGroup(
  list: ContentSource[],
  active: string,
  onChange: (source: string) => void,
): FilterGroup | undefined {
  if (list.length < 2) return undefined;
  const [first] = list;
  return {
    label: m['content.browse.source'](),
    value: active || first.id,
    neutral: first.id,
    options: list.map((s) => ({ value: s.id, label: s.name })),
    onChange,
  };
}

export function SourceBadge({ source }: { source: string }) {
  const sources = useQuery(contentQueries.sources());
  const list = sources.data ?? [];
  if (!source || list.length < 2) return null;
  return (
    <Badge variant="outline">
      {list.find((s) => s.id === source)?.name ?? source}
    </Badge>
  );
}
