import { Badge } from '@/components/ui/badge';
import {
  Item,
  ItemActions,
  ItemContent,
  ItemDescription,
  ItemTitle,
} from '@/components/ui/item';
import { Spinner } from '@/components/ui/spinner';
import { m } from '@/paraglide/messages.js';

import { kindSingular } from '../model/kinds';
import type { PendingInstall } from '../queries/installs';
import { ContentMedia } from './content-media';

export function PendingRow({
  item,
  showKind,
}: {
  item: PendingInstall;
  showKind: boolean;
}) {
  const { transfer } = item;
  const percent =
    transfer && transfer.total > 0
      ? Math.round((transfer.done / transfer.total) * 100)
      : null;
  const detail = item.dependency
    ? m['app.content.pending.dependency']({ version: item.version ?? '' })
    : (item.version ?? m['app.content.pending.resolving']());

  return (
    <Item size="sm" aria-busy="true">
      <Spinner className="mx-0.5" />
      <div className="flex min-w-0 flex-1 items-center gap-2.5 opacity-70">
        <ContentMedia src={item.iconUrl} kind={item.folder.kind} />
        <ItemContent className="min-w-0">
          <ItemTitle>{item.title}</ItemTitle>
          <ItemDescription className="line-clamp-1">{detail}</ItemDescription>
          {percent !== null && (
            <div
              role="progressbar"
              aria-label={item.title}
              aria-valuemin={0}
              aria-valuemax={100}
              aria-valuenow={percent}
              className="h-0.5 w-full max-w-48 overflow-hidden bg-muted"
            >
              <div
                className="h-full bg-primary transition-[width] duration-200"
                style={{ width: `${percent}%` }}
              />
            </div>
          )}
        </ItemContent>
      </div>
      <ItemActions>
        {showKind && (
          <Badge variant="outline">{kindSingular[item.folder.kind]()}</Badge>
        )}
        <Badge variant="secondary">{m['app.content.installing']()}</Badge>
      </ItemActions>
    </Item>
  );
}
