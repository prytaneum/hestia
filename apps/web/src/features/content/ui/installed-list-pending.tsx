import type { ListRowProps } from '@/components/list/sectioned-list';
import { Spinner } from '@/components/ui/spinner';
import { m } from '@/paraglide/messages.js';

import type { PendingInstall } from '../queries/installs';
import { ContentRow } from './installed-list-row';

export function PendingRow({
  item,
  row,
}: {
  item: PendingInstall;
  row: ListRowProps;
}) {
  const { transfer } = item;
  const percent =
    transfer && transfer.total > 0
      ? Math.round((transfer.done / transfer.total) * 100)
      : null;

  return (
    <ContentRow
      row={row}
      kind={item.folder.kind}
      iconUrl={item.iconUrl}
      name={item.title}
      muted
      detail={
        item.dependency
          ? m['app.content.pending.dependency']({ version: item.version ?? '' })
          : (item.version ?? m['app.content.pending.resolving']())
      }
      actions={[]}
    >
      <span className="flex items-center gap-1.5 text-muted-foreground tabular-nums">
        <Spinner />
        {percent === null ? m['app.content.installing']() : `${percent}%`}
      </span>
    </ContentRow>
  );
}
