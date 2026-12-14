import type { InstallStatus } from '@/api/java';
import { ErrorText } from '@/components/error-text';
import { TransferProgress } from '@/components/transfer-progress';
import { Button } from '@/components/ui/button';
import { ItemFooter } from '@/components/ui/item';
import { m } from '@/paraglide/messages.js';

import { useDismissInstall } from '../queries/installs';

export function InstallFooter({
  id,
  status,
  label,
  onRetry,
}: {
  id: string;
  status?: InstallStatus;
  label: string;
  onRetry: () => void;
}) {
  const dismiss = useDismissInstall();

  if (status?.state === 'running') {
    return (
      <ItemFooter>
        <TransferProgress
          done={status.done}
          total={status.total}
          label={label}
        />
      </ItemFooter>
    );
  }
  if (status?.state !== 'failed') return null;

  return (
    <ItemFooter className="border-t pt-2.5">
      <ErrorText error={status.error} className="min-w-0 flex-1" />
      <div className="flex shrink-0 gap-1">
        <Button variant="ghost" size="xs" onClick={() => dismiss(id)}>
          {m['app.action.dismiss']()}
        </Button>
        <Button variant="outline" size="xs" onClick={onRetry}>
          {m['app.action.retry']()}
        </Button>
      </div>
    </ItemFooter>
  );
}
