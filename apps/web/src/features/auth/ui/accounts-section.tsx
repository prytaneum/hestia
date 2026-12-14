import { PlusIcon, UserIcon } from '@phosphor-icons/react';

import type { Account } from '@/api/auth';
import { EmptyState } from '@/components/empty-state';
import { ErrorText } from '@/components/error-text';
import { SettingList } from '@/components/setting-item';
import { SettingsSection } from '@/components/settings-section';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { FieldDescription, FieldGroup } from '@/components/ui/field';
import {
  Item,
  ItemActions,
  ItemContent,
  ItemDescription,
  ItemMedia,
  ItemTitle,
} from '@/components/ui/item';
import { m } from '@/paraglide/messages.js';

import {
  useAccounts,
  useActiveAccount,
  useRemoveAccount,
  useSetActiveAccount,
} from '../queries/accounts';
import { useLogin } from '../queries/login';
import { loginError, useLoginState } from '../store';
import { AccountAvatar } from './account-avatar';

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
      <SettingsSection
        title={m['app.settings.accounts.legend']()}
        description={m['app.settings.accounts.description']()}
      >
        {accounts.length === 0 ? (
          <EmptyState
            className="border"
            icon={<UserIcon />}
            title={m['app.settings.accounts.empty_title']()}
            description={m['app.settings.accounts.empty_description']()}
            action={signIn}
          />
        ) : (
          <>
            <SettingList>
              {accounts.map((account) => (
                <AccountItem
                  key={account.id}
                  account={account}
                  active={account.id === activeId}
                />
              ))}
            </SettingList>
            <div className="flex items-center justify-between gap-4">
              <FieldDescription>
                {m['app.settings.accounts.note']()}
              </FieldDescription>
              {signIn}
            </div>
          </>
        )}
        <ErrorText error={loginError(state)} />
      </SettingsSection>
    </FieldGroup>
  );
}

function AccountItem({
  account,
  active,
}: {
  account: Account;
  active: boolean;
}) {
  const setActive = useSetActiveAccount();
  const remove = useRemoveAccount();

  return (
    <Item variant="outline" role="listitem">
      <ItemMedia>
        <AccountAvatar uuid={account.id} name={account.name} />
      </ItemMedia>
      <ItemContent>
        <ItemTitle>
          {account.name}
          {active && (
            <Badge variant="secondary">
              {m['app.settings.accounts.active']()}
            </Badge>
          )}
        </ItemTitle>
        <ItemDescription className="font-mono">{account.id}</ItemDescription>
      </ItemContent>
      <ItemActions>
        {!active && (
          <Button
            variant="outline"
            size="sm"
            disabled={setActive.isPending}
            onClick={() => setActive.mutate(account.id)}
          >
            {m['app.settings.accounts.use']()}
          </Button>
        )}
        <Button
          variant="destructive"
          size="sm"
          disabled={remove.isPending}
          onClick={() => remove.mutate(account.id)}
        >
          {m['app.account.sign_out']()}
        </Button>
      </ItemActions>
    </Item>
  );
}
