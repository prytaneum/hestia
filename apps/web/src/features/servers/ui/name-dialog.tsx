import { useId, useState } from 'react';

import { ErrorText } from '@/components/error-text';
import { Button } from '@/components/ui/button';
import {
  Dialog,
  DialogClose,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@/components/ui/dialog';
import { Field, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { Spinner } from '@/components/ui/spinner';
import { m } from '@/paraglide/messages.js';

interface NameFormProps {
  submitLabel: string;
  initial: string;
  unchanged?: 'allow' | 'refuse';
  selected?: number;
  pending: boolean;
  error: unknown;
  onSubmit: (name: string) => void;
}

export function NameDialog({
  open,
  onClose,
  title,
  description,
  ...form
}: NameFormProps & {
  open: boolean;
  onClose: () => void;
  title: string;
  description?: string;
}) {
  return (
    <Dialog
      open={open}
      onOpenChange={(next) => !next && !form.pending && onClose()}
    >
      <DialogContent>
        <DialogHeader>
          <DialogTitle>{title}</DialogTitle>
          {description && <DialogDescription>{description}</DialogDescription>}
        </DialogHeader>
        <NameForm {...form} />
      </DialogContent>
    </Dialog>
  );
}

function NameForm({
  submitLabel,
  initial,
  unchanged = 'refuse',
  selected,
  pending,
  error,
  onSubmit,
}: NameFormProps) {
  const id = useId();
  const [value, setValue] = useState(initial);
  const name = value.trim();
  const ready =
    name !== '' && (unchanged === 'allow' || name !== initial) && !pending;

  return (
    <form
      className="flex flex-col gap-4"
      onSubmit={(event) => {
        event.preventDefault();
        if (ready) onSubmit(name);
      }}
    >
      <Field>
        <FieldLabel htmlFor={id}>{m['app.servers.files.name']()}</FieldLabel>
        <Input
          id={id}
          autoFocus
          value={value}
          disabled={pending}
          onFocus={(event) => {
            if (selected !== undefined) {
              event.target.setSelectionRange(0, selected);
            }
          }}
          onChange={(event) => setValue(event.target.value)}
        />
      </Field>
      <ErrorText error={error} />
      <DialogFooter>
        <DialogClose
          disabled={pending}
          render={<Button type="button" variant="outline" />}
        >
          {m['app.action.cancel']()}
        </DialogClose>
        <Button type="submit" disabled={!ready}>
          {pending && <Spinner data-icon="inline-start" />}
          {submitLabel}
        </Button>
      </DialogFooter>
    </form>
  );
}
