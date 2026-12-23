import { CheckIcon } from '@phosphor-icons/react';
import type { ComponentProps } from 'react';

import { Button } from '@/components/ui/button';
import { Spinner } from '@/components/ui/spinner';
import { m } from '@/paraglide/messages.js';

import type { InstallState } from '../queries/browse';

export function InstallAction({
  state,
  onInstall,
  disabled,
  ...props
}: {
  state: InstallState;
  onInstall: () => void;
} & Omit<ComponentProps<typeof Button>, 'onClick' | 'children'>) {
  if (state === 'installed') {
    return (
      <span className="flex h-7 shrink-0 items-center gap-1.5 text-xs text-muted-foreground">
        <CheckIcon className="size-3.5" />
        {m['app.content.installed']()}
      </span>
    );
  }
  const installing = state === 'installing';
  return (
    <Button disabled={disabled || installing} onClick={onInstall} {...props}>
      {installing && <Spinner data-icon="inline-start" />}
      {installing ? m['app.content.installing']() : m['app.content.install']()}
    </Button>
  );
}
