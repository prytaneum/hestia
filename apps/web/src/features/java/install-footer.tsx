import type { InstallStatus } from '@/api/java';
import { Button } from '@/components/ui/button';
import { FieldError } from '@/components/ui/field';
import { ItemFooter } from '@/components/ui/item';
import { errorMessage } from '@/lib/errors';
import { m } from '@/paraglide/messages.js';

import { InstallProgress } from './install-progress';
import { useDismissInstall } from './queries';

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
        <InstallProgress status={status} label={label} />
      </ItemFooter>
    );
  }
  if (status?.state !== 'failed') return null;

  return (
    <ItemFooter className="border-t pt-2.5">
      <FieldError className="min-w-0 flex-1">
        {errorMessage(status.error)}
      </FieldError>
      <div className="flex shrink-0 gap-1">
        <Button variant="ghost" size="xs" onClick={() => dismiss(id)}>
          {m['app.settings.java.dismiss']()}
        </Button>
        <Button variant="outline" size="xs" onClick={onRetry}>
          {m['app.settings.java.retry']()}
        </Button>
      </div>
    </ItemFooter>
  );
}
