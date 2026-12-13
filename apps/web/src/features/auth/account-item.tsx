import type { Account } from '@/api/auth';
import { AccountAvatar } from '@/components/app-shell/account-avatar';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import {
  Item,
  ItemActions,
  ItemContent,
  ItemDescription,
  ItemMedia,
  ItemTitle,
} from '@/components/ui/item';
import { m } from '@/paraglide/messages.js';

import { useRemoveAccount, useSetActiveAccount } from './queries';

export function AccountItem({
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
