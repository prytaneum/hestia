import {
  CaretUpDownIcon,
  GearSixIcon,
  PlusIcon,
  SignOutIcon,
  UserIcon,
} from '@phosphor-icons/react';
import { cn } from 'cn';

import type { Account } from '@/api/auth';
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuGroup,
  DropdownMenuItem,
  DropdownMenuLabel,
  DropdownMenuRadioGroup,
  DropdownMenuRadioItem,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import {
  SidebarMenu,
  SidebarMenuButton,
  SidebarMenuItem,
} from '@/components/ui/sidebar';
import {
  useAccounts,
  useActiveAccount,
  useLogin,
  useRemoveAccount,
  useSetActiveAccount,
} from '@/features/auth/queries';
import { type LoginState, useLoginState } from '@/features/auth/store';
import { useSettingsDialog } from '@/features/settings/use-settings-dialog';
import { errorMessage } from '@/lib/errors';
import { m } from '@/paraglide/messages.js';

import { AccountAvatar } from './account-avatar';

export function NavAccount() {
  const active = useActiveAccount().data;

  return (
    <SidebarMenu>
      <SidebarMenuItem>
        {active ? <AccountMenu active={active} /> : <SignInButton />}
      </SidebarMenuItem>
    </SidebarMenu>
  );
}

function SignInButton() {
  const login = useLogin();
  const state = useLoginState();

  return (
    <SidebarMenuButton
      size="lg"
      tooltip={m['app.account.sign_in']()}
      disabled={state.status === 'waiting'}
      onClick={() => login.mutate()}
    >
      <span className="grid size-8 shrink-0 place-items-center bg-sidebar-accent text-muted-foreground ring-1 ring-sidebar-border">
        <UserIcon />
      </span>
      <AccountLabel
        title={m['app.account.sign_in']()}
        subtitle={m['app.account.not_signed_in']()}
        state={state}
      />
    </SidebarMenuButton>
  );
}

function AccountMenu({ active }: { active: Account }) {
  const accounts = useAccounts().data?.items ?? [];
  const login = useLogin();
  const setActive = useSetActiveAccount();
  const remove = useRemoveAccount();
  const state = useLoginState();
  const settings = useSettingsDialog();

  return (
    <DropdownMenu>
      <DropdownMenuTrigger
        render={<SidebarMenuButton size="lg" tooltip={active.name} />}
      >
        <AccountAvatar uuid={active.id} name={active.name} />
        <AccountLabel
          title={active.name}
          subtitle={m['app.account.minecraft']()}
          state={state}
        />
        <CaretUpDownIcon className="ml-auto" />
      </DropdownMenuTrigger>
      <DropdownMenuContent side="right" align="end" className="min-w-56">
        <DropdownMenuGroup>
          <DropdownMenuLabel>{m['app.account.accounts']()}</DropdownMenuLabel>
          <DropdownMenuRadioGroup
            value={active.id}
            onValueChange={(id: string) => setActive.mutate(id)}
          >
            {accounts.map((account) => (
              <DropdownMenuRadioItem key={account.id} value={account.id}>
                <AccountAvatar
                  uuid={account.id}
                  name={account.name}
                  size={20}
                />
                <span className="truncate">{account.name}</span>
              </DropdownMenuRadioItem>
            ))}
          </DropdownMenuRadioGroup>
        </DropdownMenuGroup>
        <DropdownMenuSeparator />
        <DropdownMenuItem
          disabled={state.status === 'waiting'}
          onClick={() => login.mutate()}
        >
          <PlusIcon />
          {m['app.account.add']()}
        </DropdownMenuItem>
        <DropdownMenuItem onClick={() => settings.open('accounts')}>
          <GearSixIcon />
          {m['app.account.manage']()}
        </DropdownMenuItem>
        <DropdownMenuItem
          variant="destructive"
          onClick={() => remove.mutate(active.id)}
        >
          <SignOutIcon />
          {m['app.account.sign_out']()}
        </DropdownMenuItem>
      </DropdownMenuContent>
    </DropdownMenu>
  );
}

function AccountLabel({
  title,
  subtitle,
  state,
}: {
  title: string;
  subtitle: string;
  state: LoginState;
}) {
  const status =
    state.status === 'waiting'
      ? m['app.account.waiting']()
      : state.status === 'error'
        ? errorMessage(state.error)
        : subtitle;

  return (
    <span className="grid flex-1 leading-tight">
      <span className="truncate font-medium">{title}</span>
      <span
        title={status}
        className={cn(
          'truncate text-[11px] text-muted-foreground',
          state.status === 'error' && 'text-destructive',
        )}
      >
        {status}
      </span>
    </span>
  );
}
