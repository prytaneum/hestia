import { TransferProgress } from '@/components/transfer-progress';
import { m } from '@/paraglide/messages.js';

import type { ActivityItem } from '../registry';

export function ActivityRow({
  item,
  onOpen,
}: {
  item: ActivityItem;
  onOpen: () => void;
}) {
  const body = (
    <>
      <span className="flex min-w-0 items-baseline justify-between gap-2">
        <span className="truncate font-medium">{item.title}</span>
        {item.detail && (
          <span className="shrink-0 text-muted-foreground">{item.detail}</span>
        )}
      </span>
      <TransferProgress
        done={item.done}
        total={item.total}
        unit={item.unit}
        label={m['app.activity.working']()}
      />
    </>
  );

  if (!item.open) {
    return <div className="flex flex-col gap-1.5 p-1.5">{body}</div>;
  }
  return (
    <button
      type="button"
      onClick={onOpen}
      className="flex w-full flex-col gap-1.5 p-1.5 text-left outline-none hover:bg-muted focus-visible:ring-1 focus-visible:ring-ring focus-visible:ring-inset"
    >
      {body}
    </button>
  );
}
