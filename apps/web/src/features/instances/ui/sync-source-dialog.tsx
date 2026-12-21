import { useState } from 'react';

import type { SyncKind } from '@/api/instance';
import { ErrorText } from '@/components/error-text';
import { OptionSelect } from '@/components/option-select';
import { QueryState } from '@/components/query-state';
import { Button } from '@/components/ui/button';
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@/components/ui/dialog';
import { Field, FieldLabel } from '@/components/ui/field';
import { Skeleton } from '@/components/ui/skeleton';
import { m } from '@/paraglide/messages.js';

import { syncLabel } from '../model/sync';
import { useInstances } from '../queries/instances';
import { useEnableSync, useSyncSources } from '../queries/sync';

export function SyncSourceDialog({
  kind,
  onClose,
}: {
  kind: SyncKind | null;
  onClose: () => void;
}) {
  return (
    <Dialog
      open={kind !== null}
      onOpenChange={(next) => {
        if (!next) onClose();
      }}
    >
      <DialogContent>
        {kind && <SourceForm kind={kind} onClose={onClose} />}
      </DialogContent>
    </Dialog>
  );
}

function SourceForm({
  kind,
  onClose,
}: {
  kind: SyncKind;
  onClose: () => void;
}) {
  const sources = useSyncSources(kind);
  const instances = useInstances().data ?? [];
  const enable = useEnableSync();
  const [chosen, setChosen] = useState<string | null>(null);

  const options = instances
    .filter(({ id }) => sources.data?.includes(id))
    .map(({ id, name }) => ({ value: id, label: name }));
  const source = chosen ?? options[0]?.value ?? null;

  return (
    <>
      <DialogHeader>
        <DialogTitle>
          {m['app.instances.sync.source.title']({
            kind: syncLabel(kind).toLowerCase(),
          })}
        </DialogTitle>
        <DialogDescription>
          {options.length > 0
            ? m['app.instances.sync.source.description']()
            : m['app.instances.sync.source.none']()}
        </DialogDescription>
      </DialogHeader>
      <QueryState query={sources} pending={<Skeleton className="h-14" />}>
        {() =>
          options.length > 0 && (
            <Field>
              <FieldLabel htmlFor="sync-source">
                {m['app.instances.sync.source.label']()}
              </FieldLabel>
              <OptionSelect
                id="sync-source"
                className="w-full"
                options={options}
                value={source}
                onChange={setChosen}
              />
            </Field>
          )
        }
      </QueryState>
      <ErrorText error={enable.error} />
      <DialogFooter>
        <Button variant="outline" size="sm" onClick={onClose}>
          {m['app.action.cancel']()}
        </Button>
        <Button
          size="sm"
          disabled={!sources.data || enable.isPending}
          onClick={() =>
            enable.mutate({ kind, source }, { onSuccess: onClose })
          }
        >
          {m['app.instances.sync.source.submit']()}
        </Button>
      </DialogFooter>
    </>
  );
}
