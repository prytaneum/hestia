import { useState } from 'react';

import type { RelocateMode } from '@/api/storage';
import { Button } from '@/components/ui/button';
import {
  Card,
  CardContent,
  CardDescription,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@/components/ui/card';
import {
  Field,
  FieldContent,
  FieldDescription,
  FieldError,
  FieldLabel,
  FieldTitle,
} from '@/components/ui/field';
import { RadioGroup, RadioGroupItem } from '@/components/ui/radio-group';
import { errorMessage } from '@/lib/errors';
import { formatBytes } from '@/lib/format';
import { m } from '@/paraglide/messages.js';

import { PathField } from './path-field';
import { type RelocateTarget, useRelocate, useStorageSize } from './queries';

export function RelocateCard({
  target,
  onClose,
}: {
  target: RelocateTarget;
  onClose: () => void;
}) {
  const relocate = useRelocate();
  const size = useStorageSize(true).data;
  const [mode, setMode] = useState<RelocateMode>('switch');

  const apply = () => relocate.mutate({ target, mode }, { onSuccess: onClose });

  return (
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
        <RadioGroup
          value={mode}
          onValueChange={(value) => setMode(value as RelocateMode)}
          disabled={relocate.isPending}
        >
          <FieldLabel htmlFor="relocate-switch">
            <Field orientation="horizontal">
              <FieldContent>
                <FieldTitle>{m['app.storage.relocate.switch']()}</FieldTitle>
                <FieldDescription>
                  {m['app.storage.relocate.switch_hint']()}
                </FieldDescription>
              </FieldContent>
              <RadioGroupItem value="switch" id="relocate-switch" />
            </Field>
          </FieldLabel>
          <FieldLabel htmlFor="relocate-move">
            <Field orientation="horizontal">
              <FieldContent>
                <FieldTitle>{m['app.storage.relocate.move']()}</FieldTitle>
                <FieldDescription>
                  {size === undefined
                    ? m['app.storage.relocate.move_hint']()
                    : m['app.storage.relocate.move_hint_size']({
                        size: formatBytes(size),
                      })}
                </FieldDescription>
              </FieldContent>
              <RadioGroupItem value="move" id="relocate-move" />
            </Field>
          </FieldLabel>
        </RadioGroup>
        {relocate.isError && (
          <FieldError>{errorMessage(relocate.error)}</FieldError>
        )}
      </CardContent>
      <CardFooter className="justify-end gap-2">
        <Button
          variant="outline"
          disabled={relocate.isPending}
          onClick={onClose}
        >
          {m['app.storage.relocate.cancel']()}
        </Button>
        <Button disabled={relocate.isPending} onClick={apply}>
          {m['app.storage.relocate.apply']()}
        </Button>
      </CardFooter>
    </Card>
  );
}
