import type { Edition } from '@/api';
import { Badge } from '@/components/ui/badge';
import { editionLabel } from '../lib/edition';

export function EditionBadge({ edition }: { edition?: Edition }) {
  if (!edition || edition === 'java') return null;
  return (
    <Badge variant="outline" className="shrink-0">
      {editionLabel[edition]()}
    </Badge>
  );
}
