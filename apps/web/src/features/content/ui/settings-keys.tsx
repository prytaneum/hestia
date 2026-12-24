import { PencilSimpleIcon, TrashIcon } from '@phosphor-icons/react';

import type { ProviderInfo } from '@/api/content';
import type { Remote } from '@/api/daemon';
import { ActionMenu } from '@/components/action-menu';
import { ErrorText } from '@/components/error-text';
import { QueryState } from '@/components/query-state';
import { SettingItem, SettingList } from '@/components/setting-item';
import { SettingsSection } from '@/components/settings-section';
import { Button } from '@/components/ui/button';
import { FieldGroup } from '@/components/ui/field';
import { linkLabel, remoteLabel, useRemotes } from '@/features/daemon';
import { m } from '@/paraglide/messages.js';

import { keyLabel } from '../model/keys';
import {
  useChangeKey,
  useProviders,
  useRemoteProvider,
} from '../queries/providers';
import { keyStore } from '../store';

export function KeysSection() {
  const providers = useProviders(null);
  return (
    <FieldGroup>
      <QueryState query={providers}>
        {(list) =>
          list
            .filter(({ key }) => key !== null)
            .map((provider) => (
              <ProviderKeys key={provider.id} provider={provider} />
            ))
        }
      </QueryState>
    </FieldGroup>
  );
}

function ProviderKeys({ provider }: { provider: ProviderInfo }) {
  const remotes = useRemotes().data ?? [];
  return (
    <SettingsSection
      title={provider.name}
      description={m['app.content.key.legend']({ provider: provider.name })}
    >
      <SettingList>
        <KeyItem provider={provider} remote={null} />
        {remotes
          .filter((remote) => !remote.sharesHome)
          .map((remote) => (
            <RemoteKey key={remote.name} id={provider.id} remote={remote} />
          ))}
      </SettingList>
    </SettingsSection>
  );
}

function RemoteKey({ id, remote }: { id: string; remote: Remote }) {
  const provider = useRemoteProvider(remote, id);
  if (remote.state === 'connected' && provider?.key) {
    return <KeyItem provider={provider} remote={remote} />;
  }
  return (
    <SettingItem
      label={remoteLabel(remote)}
      description={
        remote.state === 'unreachable'
          ? m['app.content.key.unreachable']()
          : linkLabel(remote)
      }
    />
  );
}

function KeyItem({
  provider,
  remote,
}: {
  provider: ProviderInfo;
  remote: Remote | null;
}) {
  const change = useChangeKey({ provider, remote });
  const edit = () => keyStore.actions.open({ provider, remote });

  return (
    <SettingItem
      label={
        remote ? remoteLabel(remote) : m['app.content.key.this_computer']()
      }
      description={
        change.error ? <ErrorText error={change.error} /> : keyLabel(provider)
      }
    >
      {provider.key?.custom ? (
        <ActionMenu
          actions={[
            {
              id: 'change',
              label: m['app.content.key.change'](),
              icon: PencilSimpleIcon,
              onSelect: edit,
            },
            {
              id: 'remove',
              label: m['app.content.key.remove'](),
              icon: TrashIcon,
              onSelect: () => change.mutate({ type: 'remove' }),
              disabled: change.isPending,
              destructive: true,
            },
          ]}
        />
      ) : (
        <Button variant="outline" size="sm" onClick={edit}>
          {m['app.content.key.add']()}
        </Button>
      )}
    </SettingItem>
  );
}
