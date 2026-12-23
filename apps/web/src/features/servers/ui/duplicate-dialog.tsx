import { useEffect, useId, useState } from 'react';

import type { Server } from '@/api/server';
import { NameDialog } from '@/components/name-dialog';
import { Checkbox } from '@/components/ui/checkbox';
import { Label } from '@/components/ui/label';
import { kindLabel } from '@/features/content';
import { copyName, nameKey, nameKeys } from '@/lib/names';
import { m } from '@/paraglide/messages.js';

import { useDuplicateServer, useServersOn } from '../queries/servers';
import { useServerSoftware } from '../queries/software';
import { useServerTasks } from '../queries/tasks';
import { useDuplicateDialog } from '../store';

export function DuplicateServerDialog({
  onDuplicated,
}: {
  onDuplicated?: () => void;
}) {
  const { isOpen, target, close } = useDuplicateDialog();
  if (!isOpen || !target) return null;
  return (
    <DuplicateForm
      server={target}
      onClose={close}
      onDuplicated={() => {
        close();
        onDuplicated?.();
      }}
    />
  );
}

function DuplicateForm({
  server,
  onClose,
  onDuplicated,
}: {
  server: Server;
  onClose: () => void;
  onDuplicated: () => void;
}) {
  const id = useId();
  const { name } = server;
  const duplicate = useDuplicateServer();
  const taken = nameKeys(useServersOn(server.remote));
  const count = useServerTasks(server, true).data?.length ?? 0;
  const content = useServerSoftware(server)?.content.find(
    (kind) => kind === 'plugin' || kind === 'mod',
  );
  const [tasks, setTasks] = useState(false);
  const listed =
    duplicate.isPending && taken.has(nameKey(duplicate.variables.copy.name));
  useEffect(() => {
    if (listed) onDuplicated();
  }, [listed, onDuplicated]);
  const initial = copyName(name, taken);

  return (
    <NameDialog
      open
      onClose={onClose}
      title={m['app.servers.duplicate.title']({ name })}
      description={
        content
          ? m['app.servers.duplicate.description_content']({
              name,
              content: kindLabel[content]().toLowerCase(),
            })
          : m['app.servers.duplicate.description']({ name })
      }
      submitLabel={m['app.action.duplicate']()}
      initial={initial}
      unchanged="allow"
      selected={initial.length}
      validate={(value) =>
        taken.has(nameKey(value))
          ? m['app.name.taken']({ name: value })
          : undefined
      }
      pending={duplicate.isPending}
      error={duplicate.error}
      onSubmit={(value) =>
        duplicate.mutate(
          { source: server, copy: { name: value, tasks } },
          { onSuccess: onDuplicated },
        )
      }
    >
      {count > 0 && (
        <Label htmlFor={id} className="font-normal">
          <Checkbox
            id={id}
            checked={tasks}
            disabled={duplicate.isPending}
            onCheckedChange={(next) => setTasks(next === true)}
          />
          {m['app.servers.duplicate.tasks']({ count })}
        </Label>
      )}
    </NameDialog>
  );
}
