import {
  ArrowClockwiseIcon,
  CheckCircleIcon,
  WarningCircleIcon,
} from '@phosphor-icons/react';

import { Badge } from '@/components/ui/badge';
import { Spinner } from '@/components/ui/spinner';
import { m } from '@/paraglide/messages.js';

import type { ContentStore } from '../model/host';
import { useInstallContent } from '../queries/files';
import {
  type SessionInstall,
  type SessionStatus,
  useInstallSession,
} from '../queries/installs';

export function BrowseSession({
  store,
  since,
}: {
  store: ContentStore;
  since: number;
}) {
  const session = useInstallSession(store.id, since);
  const install = useInstallContent(store);
  if (session.length === 0) return null;
  const count = (status: SessionStatus) =>
    String(session.filter((item) => item.status === status).length);

  return (
    <div className="flex shrink-0 items-center gap-3 border-t px-6 py-2.5">
      <span className="shrink-0 text-xs font-medium text-muted-foreground">
        {m['app.content.session.title']()}
      </span>
      <ul className="flex min-w-0 flex-1 gap-1.5 overflow-x-auto">
        {session.map((item) => (
          <li key={item.key} className="shrink-0">
            <SessionChip
              item={item}
              onRetry={() => install.mutate(item.install)}
            />
          </li>
        ))}
      </ul>
      <span className="shrink-0 text-xs text-muted-foreground tabular-nums">
        {m['app.content.session.summary']({
          installed: count('success'),
          installing: count('pending'),
          failed: count('error'),
        })}
      </span>
    </div>
  );
}

function SessionChip({
  item: { install, status },
  onRetry,
}: {
  item: SessionInstall;
  onRetry: () => void;
}) {
  const label = (
    <>
      {status === 'pending' && <Spinner data-icon="inline-start" />}
      {status === 'success' && (
        <CheckCircleIcon data-icon="inline-start" weight="fill" />
      )}
      {status === 'error' && (
        <WarningCircleIcon
          data-icon="inline-start"
          weight="fill"
          className="text-destructive"
        />
      )}
      <span className="max-w-32 truncate">{install.title}</span>
    </>
  );

  if (status !== 'error') {
    return <Badge variant="outline">{label}</Badge>;
  }
  return (
    <Badge
      variant="outline"
      render={
        <button
          type="button"
          onClick={onRetry}
          title={m['app.action.retry']()}
          aria-label={`${m['app.action.retry']()} ${install.title}`}
        />
      }
    >
      {label}
      <ArrowClockwiseIcon data-icon="inline-end" />
    </Badge>
  );
}
