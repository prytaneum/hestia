import { ArrowCircleUpIcon, CopyIcon, TrashIcon } from '@phosphor-icons/react';
import { useState } from 'react';

import type { InstallStatus, JavaUpdate, Runtime } from '@/api/java';
import { ActionMenu } from '@/components/action-menu';
import { ConfirmDialog } from '@/components/confirm-dialog';
import { ErrorText } from '@/components/error-text';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Item, ItemActions, ItemFooter } from '@/components/ui/item';
import { useCopy } from '@/hooks/use-copy';
import { m } from '@/paraglide/messages.js';

import { runtimeLabel } from '../model/labels';
import { useUpdateJava } from '../queries/installs';
import { useRemoveJava } from '../queries/runtimes';
import { InstallFooter } from './install-footer';
import { RuntimeContent } from './runtime-content';

export function RuntimeItem({
  runtime,
  update,
  status,
}: {
  runtime: Runtime;
  update?: JavaUpdate;
  status?: InstallStatus;
}) {
  const updateJava = useUpdateJava();
  const remove = useRemoveJava();
  const [confirming, setConfirming] = useState(false);
  const running = status?.state === 'running';

  const removeRuntime = () => remove.mutate(runtime);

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
          <ErrorText error={remove.error} />
        </ItemFooter>
      )}
      <ConfirmDialog
        open={confirming}
        onOpenChange={setConfirming}
        title={m['app.settings.java.uninstall_title']({
          name: runtimeLabel(runtime),
        })}
        description={m['app.settings.java.uninstall_description']()}
        confirmLabel={m['app.settings.java.uninstall']()}
        onConfirm={() => {
          removeRuntime();
          setConfirming(false);
        }}
      />
    </Item>
  );
}

function RuntimeMenu({
  runtime,
  busy,
  onRemove,
}: {
  runtime: Runtime;
  busy: boolean;
  onRemove: () => void;
}) {
  const { copy } = useCopy();

  return (
    <ActionMenu
      actions={[
        {
          id: 'copy-path',
          label: m['app.action.copy_path'](),
          icon: CopyIcon,
          onSelect: () => copy(runtime.executable),
        },
        {
          id: 'remove',
          label:
            runtime.source.kind === 'managed'
              ? m['app.settings.java.uninstall']()
              : m['app.settings.java.remove'](),
          icon: TrashIcon,
          onSelect: onRemove,
          disabled: busy,
          destructive: true,
        },
      ]}
    />
  );
}
