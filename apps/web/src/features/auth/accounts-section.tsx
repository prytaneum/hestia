import { PlusIcon, UserIcon } from '@phosphor-icons/react';

import { Button } from '@/components/ui/button';
import {
  Empty,
  EmptyContent,
  EmptyDescription,
  EmptyHeader,
  EmptyMedia,
  EmptyTitle,
} from '@/components/ui/empty';
import {
  FieldDescription,
  FieldError,
  FieldGroup,
  FieldLegend,
  FieldSet,
} from '@/components/ui/field';
import { ItemGroup } from '@/components/ui/item';
import { errorMessage } from '@/lib/errors';
import { m } from '@/paraglide/messages.js';

import { AccountItem } from './account-item';
import { useAccounts, useActiveAccount, useLogin } from './queries';
import { useLoginState } from './store';

export function AccountsSection() {
  const accounts = useAccounts().data?.items ?? [];
  const activeId = useActiveAccount().data?.id;
  const login = useLogin();
  const state = useLoginState();
  const waiting = state.status === 'waiting';

  const signIn = (
    <Button
      variant="outline"
      size="sm"
      disabled={waiting}
      onClick={() => login.mutate()}
    >
      <PlusIcon data-icon="inline-start" />
      {waiting ? m['app.account.waiting']() : m['app.account.add']()}
    </Button>
  );

  return (
    <FieldGroup>
      <FieldSet>
        <FieldLegend>{m['app.settings.accounts.legend']()}</FieldLegend>
        <FieldDescription>
          {m['app.settings.accounts.description']()}
        </FieldDescription>
        {accounts.length === 0 ? (
          <Empty className="border">
            <EmptyHeader>
              <EmptyMedia variant="icon">
                <UserIcon />
              </EmptyMedia>
              <EmptyTitle>
                {m['app.settings.accounts.empty_title']()}
              </EmptyTitle>
              <EmptyDescription>
                {m['app.settings.accounts.empty_description']()}
              </EmptyDescription>
            </EmptyHeader>
            <EmptyContent>{signIn}</EmptyContent>
          </Empty>
        ) : (
          <>
            <ItemGroup className="gap-2">
              {accounts.map((account) => (
                <AccountItem
                  key={account.id}
                  account={account}
                  active={account.id === activeId}
                />
              ))}
            </ItemGroup>
            <div className="flex items-center justify-between gap-4">
              <FieldDescription>
                {m['app.settings.accounts.note']()}
              </FieldDescription>
              {signIn}
            </div>
          </>
        )}
        {state.status === 'error' && (
          <FieldError>{errorMessage(state.error)}</FieldError>
        )}
      </FieldSet>
    </FieldGroup>
  );
}
