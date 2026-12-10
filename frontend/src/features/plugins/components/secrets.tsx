import { useMutation, useQuery } from '@tanstack/react-query';
import { useState } from 'react';
import type { PluginInfo } from '@/api';
import { SaveButton, SaveStatus } from '@/components/controls/save-button';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { useSaveState } from '@/hooks/use-save-state';
import { m } from '@/paraglide/messages.js';
import { pluginMutations, pluginQueries } from '@/queries/plugin';
import { PluginFault } from './fault';

const SECRETS = 'secrets';

export function PluginSecrets({ plugin }: { plugin: PluginInfo }) {
  const grant = useQuery(pluginQueries.grant(plugin.id));
  if (!grant.data?.granted.includes(SECRETS)) return null;
  return <SecretForm plugin={plugin} />;
}

function SecretForm({ plugin }: { plugin: PluginInfo }) {
  const store = useMutation({
    ...pluginMutations.setSecret(plugin.id),
    meta: { notify: false },
  });
  const { state, run } = useSaveState();
  const [key, setKey] = useState('');
  const [value, setValue] = useState('');
  const [fault, setFault] = useState<unknown>();
  const ready = key.trim() !== '' && value !== '';

  const submit = () =>
    run(async () => {
      setFault(undefined);
      try {
        await store.mutateAsync(
          { key: key.trim(), value },
          {
            onSettled: () => {
              store.reset();
              setValue('');
            },
          },
        );
        setKey('');
      } catch (error) {
        setFault(error);
        throw error;
      }
    });

  return (
    <section className="max-w-xl space-y-2">
      <h2 className="font-heading text-xs font-semibold">
        {m['plugin.manager.secrets.title']()}
      </h2>
      <p className="text-xs text-muted-foreground">
        {m['plugin.manager.secrets.description']()}
      </p>
      <form
        className="flex items-end gap-2"
        onSubmit={(event) => {
          event.preventDefault();
          if (ready && state !== 'saving') void submit();
        }}
      >
        <div className="min-w-0 flex-1 space-y-1">
          <Label htmlFor={`secret-key-${plugin.id}`}>
            {m['plugin.manager.secrets.key']()}
          </Label>
          <Input
            id={`secret-key-${plugin.id}`}
            value={key}
            autoComplete="off"
            className="font-mono"
            onChange={(event) => setKey(event.target.value)}
          />
        </div>
        <div className="min-w-0 flex-1 space-y-1">
          <Label htmlFor={`secret-value-${plugin.id}`}>
            {m['plugin.manager.secrets.value']()}
          </Label>
          <Input
            id={`secret-value-${plugin.id}`}
            type="password"
            value={value}
            autoComplete="off"
            onChange={(event) => setValue(event.target.value)}
          />
        </div>
        <SaveButton type="submit" state={state} disabled={!ready} />
        <SaveStatus state={state} />
      </form>
      <PluginFault error={fault} />
    </section>
  );
}
