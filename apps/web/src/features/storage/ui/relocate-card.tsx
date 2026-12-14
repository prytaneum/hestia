import type { RelocateMode } from '@/api/storage';
import { ErrorText } from '@/components/error-text';
import { useAppForm } from '@/components/form/use-app-form';
import { RadioCard } from '@/components/radio-card';
import { Button } from '@/components/ui/button';
import {
  Card,
  CardContent,
  CardDescription,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@/components/ui/card';
import { RadioGroup } from '@/components/ui/radio-group';
import { formatBytes } from '@/lib/format';
import { m } from '@/paraglide/messages.js';

import { useStorageSize } from '../queries/info';
import { type RelocateTarget, useRelocate } from '../queries/relocate';
import { PathField } from './path-field';

export function RelocateCard({
  target,
  onClose,
}: {
  target: RelocateTarget;
  onClose: () => void;
}) {
  const relocate = useRelocate();
  const size = useStorageSize().data;
  const form = useAppForm({
    defaultValues: { mode: 'switch' as RelocateMode },
    onSubmit: ({ value }) =>
      relocate.mutate({ target, mode: value.mode }, { onSuccess: onClose }),
  });

  return (
    <form
      onSubmit={(event) => {
        event.preventDefault();
        void form.handleSubmit();
      }}
    >
      <Card size="sm">
        <CardHeader>
          <CardTitle>
            {target.kind === 'reset'
              ? m['app.storage.relocate.title_reset']()
              : m['app.storage.relocate.title_change']()}
          </CardTitle>
          <CardDescription>
            {m['app.storage.relocate.description']()}
          </CardDescription>
        </CardHeader>
        <CardContent className="flex flex-col gap-3">
          <PathField path={target.path} />
          <form.Field name="mode">
            {(field) => (
              <RadioGroup
                name={field.name}
                value={field.state.value}
                onValueChange={(value) =>
                  field.handleChange(value as RelocateMode)
                }
                disabled={relocate.isPending}
              >
                <RadioCard
                  id="relocate-switch"
                  value="switch"
                  title={m['app.storage.relocate.switch']()}
                  description={m['app.storage.relocate.switch_hint']()}
                />
                <RadioCard
                  id="relocate-move"
                  value="move"
                  title={m['app.storage.relocate.move']()}
                  description={
                    size === undefined
                      ? m['app.storage.relocate.move_hint']()
                      : m['app.storage.relocate.move_hint_size']({
                          size: formatBytes(size),
                        })
                  }
                />
              </RadioGroup>
            )}
          </form.Field>
          <ErrorText error={relocate.error} />
        </CardContent>
        <CardFooter className="justify-end gap-2">
          <Button
            type="button"
            variant="outline"
            disabled={relocate.isPending}
            onClick={onClose}
          >
            {m['app.action.cancel']()}
          </Button>
          <Button type="submit" disabled={relocate.isPending}>
            {m['app.storage.relocate.apply']()}
          </Button>
        </CardFooter>
      </Card>
    </form>
  );
}
