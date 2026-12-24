import { useId, useState } from 'react';

import { ErrorText } from '@/components/error-text';
import { RadioCard } from '@/components/radio-card';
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
import { Field, FieldDescription, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { RadioGroup } from '@/components/ui/radio-group';
import { Spinner } from '@/components/ui/spinner';
import { remoteLabel } from '@/features/daemon';
import { m } from '@/paraglide/messages.js';

import { useChangeKey, useProviders } from '../queries/providers';
import { type KeyTarget, useKeyDialog } from '../store';

export function KeyDialog() {
  const { isOpen, target, close } = useKeyDialog();
  return (
    <Dialog open={isOpen} onOpenChange={(open) => !open && close()}>
      <DialogContent className="sm:max-w-md">
        {target && <KeyForm target={target} onDone={close} />}
      </DialogContent>
    </Dialog>
  );
}

function KeyForm({
  target,
  onDone,
}: {
  target: KeyTarget;
  onDone: () => void;
}) {
  const id = useId();
  const { provider, remote } = target;
  const change = useChangeKey(target);
  const shareable =
    useProviders(null).data?.find(({ id }) => id === provider.id)?.key
      ?.custom === true;
  const [sharing, setSharing] = useState(true);
  const [key, setKey] = useState('');
  const canShare = remote !== null && shareable;
  const share = canShare && sharing;
  const name = provider.name;
  const url = provider.key?.url;

  return (
    <form
      className="flex flex-col gap-5"
      onSubmit={(event) => {
        event.preventDefault();
        change.mutate(
          share ? { type: 'share' } : { type: 'set', key: key.trim() },
          { onSuccess: onDone },
        );
      }}
    >
      <DialogHeader>
        <DialogTitle>
          {remote
            ? m['app.content.key.title_remote']({
                provider: name,
                remote: remoteLabel(remote),
              })
            : m['app.content.key.title']({ provider: name })}
        </DialogTitle>
        <DialogDescription>
          {remote
            ? m['app.content.key.description_remote']({
                provider: name,
                remote: remoteLabel(remote),
              })
            : m['app.content.key.description']()}
        </DialogDescription>
      </DialogHeader>
      {canShare && (
        <RadioGroup
          value={sharing}
          disabled={change.isPending}
          onValueChange={setSharing}
        >
          <RadioCard
            id={`${id}-share`}
            value={true}
            title={m['app.content.key.share']()}
            description={m['app.content.key.share_hint']({
              remote: remoteLabel(remote),
            })}
          />
          <RadioCard
            id={`${id}-own`}
            value={false}
            title={m['app.content.key.own']()}
          />
        </RadioGroup>
      )}
      {!share && (
        <Field>
          <FieldLabel htmlFor={`${id}-key`}>
            {m['app.content.key.label']()}
          </FieldLabel>
          <Input
            id={`${id}-key`}
            type="password"
            autoComplete="off"
            autoFocus
            className="font-mono"
            placeholder={m['app.content.key.placeholder']()}
            value={key}
            onChange={(event) => setKey(event.target.value)}
          />
          {url && (
            <FieldDescription>
              {m['app.content.key.create']()}{' '}
              <a href={url} target="_blank" rel="noopener noreferrer">
                {new URL(url).host}
              </a>
            </FieldDescription>
          )}
        </Field>
      )}
      <ErrorText error={change.error} />
      <DialogFooter>
        <DialogClose render={<Button type="button" variant="outline" />}>
          {m['app.action.cancel']()}
        </DialogClose>
        <Button
          type="submit"
          disabled={change.isPending || (!share && !key.trim())}
        >
          {change.isPending && <Spinner data-icon="inline-start" />}
          {m['app.action.save']()}
        </Button>
      </DialogFooter>
    </form>
  );
}
