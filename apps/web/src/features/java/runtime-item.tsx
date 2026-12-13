import { ArrowCircleUpIcon } from '@phosphor-icons/react';
import { useState } from 'react';

import type { InstallStatus, Runtime, Update } from '@/api/java';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { FieldError } from '@/components/ui/field';
import { Item, ItemActions, ItemFooter } from '@/components/ui/item';
import { errorMessage } from '@/lib/errors';
import { m } from '@/paraglide/messages.js';

import { InstallFooter } from './install-footer';
import { majorLabel } from './labels';
import { useRemoveJava, useUpdateJava } from './queries';
import { RuntimeContent } from './runtime-content';
import { RuntimeMenu } from './runtime-menu';
import { UninstallDialog } from './uninstall-dialog';

export function RuntimeItem({
  runtime,
  update,
  status,
}: {
  runtime: Runtime;
  update?: Update;
  status?: InstallStatus;
}) {
  const updateJava = useUpdateJava();
  const remove = useRemoveJava();
  const [confirming, setConfirming] = useState(false);
  const running = status?.state === 'running';

  const removeRuntime = () => remove.mutate(runtime.id);

  return (
    <Item variant="outline" role="listitem">
      <RuntimeContent
        runtime={runtime}
        badge={
          update &&
          !running && (
            <Badge variant="secondary">
              {m['app.settings.java.update_available']({
                version: update.available.version,
              })}
            </Badge>
          )
        }
      />
      <ItemActions>
        {update && !running && (
          <Button
            variant="outline"
            size="sm"
            disabled={updateJava.isPending}
            onClick={() => updateJava.mutate(runtime.id)}
          >
            <ArrowCircleUpIcon data-icon="inline-start" />
            {m['app.settings.java.update']()}
          </Button>
        )}
        <RuntimeMenu
          runtime={runtime}
          busy={running || remove.isPending}
          onRemove={() =>
            runtime.source.kind === 'managed'
              ? setConfirming(true)
              : removeRuntime()
          }
        />
      </ItemActions>
      <InstallFooter
        id={runtime.id}
        status={status}
        label={m['app.settings.java.updating']()}
        onRetry={() => updateJava.mutate(runtime.id)}
      />
      {remove.isError && (
        <ItemFooter>
          <FieldError>{errorMessage(remove.error)}</FieldError>
        </ItemFooter>
      )}
      <UninstallDialog
        name={`${majorLabel(runtime.major)} (${runtime.version})`}
        open={confirming}
        onOpenChange={setConfirming}
        onConfirm={removeRuntime}
      />
    </Item>
  );
}
