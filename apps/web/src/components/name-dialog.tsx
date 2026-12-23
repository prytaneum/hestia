import { type ReactNode, useId, useState } from 'react';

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
import { Field, FieldError, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { Spinner } from '@/components/ui/spinner';
import { m } from '@/paraglide/messages.js';

interface NameFormProps {
  submitLabel: string;
  initial: string;
  unchanged?: 'allow' | 'refuse';
  selected?: number;
  children?: ReactNode;
  validate?: (name: string) => string | undefined;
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
  children,
  validate,
  pending,
  error,
  onSubmit,
}: NameFormProps) {
  const id = useId();
  const [value, setValue] = useState(initial);
  const name = value.trim();
  const problem = pending ? undefined : validate?.(name);
  const ready =
    name !== '' &&
    (unchanged === 'allow' || name !== initial) &&
    !problem &&
    !pending;

  return (
    <form
      className="flex flex-col gap-4"
      onSubmit={(event) => {
        event.preventDefault();
        if (ready) onSubmit(name);
      }}
    >
      <Field data-invalid={problem !== undefined}>
        <FieldLabel htmlFor={id}>{m['app.name.label']()}</FieldLabel>
        <Input
          id={id}
          autoFocus
          value={value}
          disabled={pending}
          aria-invalid={problem !== undefined}
          onFocus={(event) => {
            if (selected !== undefined) {
              event.target.setSelectionRange(0, selected);
            }
          }}
          onChange={(event) => setValue(event.target.value)}
        />
        {problem && <FieldError>{problem}</FieldError>}
      </Field>
      {children}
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
