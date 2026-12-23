import type { Instance } from '@/api/instance';
import { NameDialog } from '@/components/name-dialog';
import { copyName, nameKey, nameKeys } from '@/lib/names';
import { m } from '@/paraglide/messages.js';

import { useInstances } from '../queries/instances';
import { useDuplicateInstance } from '../queries/packs';
import { useDuplicateDialog } from '../store';

export function DuplicateInstanceDialog({
  onDuplicated,
}: {
  onDuplicated?: () => void;
}) {
  const { isOpen, target, close } = useDuplicateDialog();
  if (!isOpen || !target) return null;
  return (
    <DuplicateForm
      instance={target}
      onClose={close}
      onDuplicated={() => {
        close();
        onDuplicated?.();
      }}
    />
  );
}

function DuplicateForm({
  instance: { id, name },
  onClose,
  onDuplicated,
}: {
  instance: Instance;
  onClose: () => void;
  onDuplicated: () => void;
}) {
  const duplicate = useDuplicateInstance();
  const taken = nameKeys(useInstances().data ?? []);
  const initial = copyName(name, taken);

  return (
    <NameDialog
      open
      onClose={onClose}
      title={m['app.instances.duplicate.title']({ name })}
      description={m['app.instances.duplicate.description']()}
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
        duplicate.mutate({ id, name: value }, { onSuccess: onDuplicated })
      }
    />
  );
}
