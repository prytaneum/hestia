import {
  PackageIcon,
  PlusIcon,
  TrashIcon,
  WarningCircleIcon,
} from '@phosphor-icons/react';
import { useMutation, useQuery } from '@tanstack/react-query';
import { useState } from 'react';
import { errorHint, errorMessage, type RepositoryInfo } from '@/api';
import { AppDialog, DialogBody, DialogFooter } from '@/components/dialog';
import { Empty } from '@/components/empty';
import { Page } from '@/components/page';
import { Bone } from '@/components/skeleton';
import { Button } from '@/components/ui/button';
import { ConfirmDialog } from '@/components/ui/confirm-dialog';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { Spinner } from '@/components/ui/spinner';
import { Textarea } from '@/components/ui/textarea';
import { m } from '@/paraglide/messages.js';
import { pluginMutations, pluginQueries } from '@/queries/plugin';
import {
  DeveloperSwitch,
  Fingerprint,
  PluginFault,
  PluginViews,
} from './components';

export function RepositoriesPage() {
  const { data, error, isPending } = useQuery(pluginQueries.repositories());
  const [adding, setAdding] = useState(false);

  return (
    <Page
      title={m['plugin.manager.title']()}
      subtitle={m['plugin.manager.subtitle']()}
      tabs={<PluginViews />}
      actions={
        <>
          <Button size="sm" onClick={() => setAdding(true)}>
            <PlusIcon aria-hidden />
            {m['plugin.manager.repositories.add.action']()}
          </Button>
          <DeveloperSwitch />
        </>
      }
      loading={isPending}
      skeleton={<Bone className="h-24" />}
    >
      {error ? (
        <Empty
          icon={WarningCircleIcon}
          tone="destructive"
          description={errorHint(error) || undefined}
        >
          {errorMessage(error)}
        </Empty>
      ) : data?.length ? (
        <ul className="divide-y divide-border border border-border">
          {data.map((repository) => (
            <RepositoryRow key={repository.id} repository={repository} />
          ))}
        </ul>
      ) : (
        <Empty icon={PackageIcon}>
          {m['plugin.manager.repositories.empty']()}
        </Empty>
      )}
      {adding && <AddRepositoryDialog onClose={() => setAdding(false)} />}
    </Page>
  );
}

function RepositoryRow({ repository }: { repository: RepositoryInfo }) {
  const remove = useMutation({
    ...pluginMutations.removeRepository(repository.id),
    meta: { notify: false },
  });

  return (
    <li className="flex items-center gap-4 px-4 py-3">
      <div className="min-w-0 flex-1 space-y-0.5">
        <p className="truncate font-mono text-sm font-medium">
          {repository.id}
        </p>
        <p className="truncate text-xs text-muted-foreground">
          {repository.url}
        </p>
        <PluginFault error={remove.error} />
      </div>
      <div className="flex min-w-0 items-center gap-1.5 text-muted-foreground">
        <span className="text-xs">
          {m['plugin.manager.repositories.signer']()}
        </span>
        <Fingerprint value={repository.signer} />
      </div>
      <ConfirmDialog
        trigger={
          <Button
            variant="ghost"
            size="icon-sm"
            disabled={remove.isPending}
            aria-label={m['plugin.manager.repositories.remove.action']({
              id: repository.id,
            })}
          >
            {remove.isPending ? <Spinner /> : <TrashIcon aria-hidden />}
          </Button>
        }
        title={m['plugin.manager.repositories.remove.title']({
          id: repository.id,
        })}
        description={m['plugin.manager.repositories.remove.description']()}
        confirmLabel={m['app.action.remove']()}
        destructive
        onConfirm={() => remove.mutate()}
      />
    </li>
  );
}

function AddRepositoryDialog({ onClose }: { onClose: () => void }) {
  const add = useMutation({
    ...pluginMutations.addRepository(),
    meta: { notify: false },
  });
  const [id, setId] = useState('');
  const [url, setUrl] = useState('');
  const [key, setKey] = useState('');
  const ready = id.trim() && url.trim() && key.trim() && !add.isPending;

  return (
    <AppDialog
      open
      onOpenChange={(open) => !open && !add.isPending && onClose()}
      title={m['plugin.manager.repositories.add.title']()}
      description={m['plugin.manager.repositories.add.description']()}
    >
      <form
        className="flex min-h-0 flex-1 flex-col gap-4"
        onSubmit={(event) => {
          event.preventDefault();
          if (!ready) return;
          add.mutate(
            { id: id.trim(), url: url.trim(), key: key.trim() },
            { onSuccess: onClose },
          );
        }}
      >
        <DialogBody className="space-y-4">
          <div className="space-y-2">
            <Label htmlFor="repository-id">
              {m['plugin.manager.repositories.add.id']()}
            </Label>
            <Input
              id="repository-id"
              value={id}
              onChange={(e) => setId(e.target.value)}
            />
          </div>
          <div className="space-y-2">
            <Label htmlFor="repository-url">
              {m['plugin.manager.repositories.add.url']()}
            </Label>
            <Input
              id="repository-url"
              value={url}
              placeholder="https://example.com/index.json"
              onChange={(e) => setUrl(e.target.value)}
            />
          </div>
          <div className="space-y-2">
            <Label htmlFor="repository-key">
              {m['plugin.manager.repositories.add.key']()}
            </Label>
            <Textarea
              id="repository-key"
              rows={2}
              value={key}
              className="font-mono"
              onChange={(e) => setKey(e.target.value)}
            />
          </div>
          <PluginFault error={add.error} />
        </DialogBody>
        <DialogFooter>
          <Button
            type="button"
            variant="ghost"
            disabled={add.isPending}
            onClick={onClose}
          >
            {m['app.action.cancel']()}
          </Button>
          <Button type="submit" disabled={!ready}>
            {add.isPending ? (
              <Spinner />
            ) : (
              m['plugin.manager.repositories.add.submit']()
            )}
          </Button>
        </DialogFooter>
      </form>
    </AppDialog>
  );
}
