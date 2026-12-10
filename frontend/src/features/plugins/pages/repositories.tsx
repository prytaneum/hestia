import {
  PackageIcon,
  PlusIcon,
  SealCheckIcon,
  TrashIcon,
  WarningCircleIcon,
} from '@phosphor-icons/react';
import { useMutation, useQuery } from '@tanstack/react-query';
import { useState } from 'react';
import {
  errorHint,
  errorMessage,
  type RepositoryInfo,
  type RepositoryPreview,
} from '@/api';
import { ListingCard } from '@/components/display/listing-card';
import { Notice } from '@/components/display/warning-notice';
import {
  AppDialog,
  DialogBody,
  DialogFooter,
} from '@/components/layout/dialog';
import { Empty } from '@/components/layout/empty';
import { Button } from '@/components/ui/button';
import { ConfirmDialog } from '@/components/ui/confirm-dialog';
import { Field, FieldDescription, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { Spinner } from '@/components/ui/spinner';
import { m } from '@/paraglide/messages.js';
import { pluginMutations, pluginQueries } from '@/queries/plugin';
import {
  Facts,
  Fingerprint,
  PLUGIN_GRID,
  PluginFault,
  PluginManager,
} from '../components';

export function RepositoriesPage() {
  const { data, error, isPending } = useQuery(pluginQueries.repositories());
  const [adding, setAdding] = useState(false);

  return (
    <PluginManager
      actions={
        <Button size="sm" onClick={() => setAdding(true)}>
          <PlusIcon aria-hidden />
          {m['plugin.manager.repositories.add.action']()}
        </Button>
      }
      loading={isPending}
    >
      {error ? (
        <Empty
          className="flex-1"
          icon={WarningCircleIcon}
          tone="destructive"
          description={errorHint(error) || undefined}
        >
          {errorMessage(error)}
        </Empty>
      ) : data?.length ? (
        <div className={PLUGIN_GRID}>
          {data.map((repository) => (
            <RepositoryCard key={repository.id} repository={repository} />
          ))}
        </div>
      ) : (
        <Empty
          className="flex-1"
          icon={PackageIcon}
          description={m['plugin.manager.repositories.emptyHint']()}
          action={
            <Button size="sm" variant="outline" onClick={() => setAdding(true)}>
              {m['plugin.manager.repositories.add.action']()}
            </Button>
          }
        >
          {m['plugin.manager.repositories.empty']()}
        </Empty>
      )}
      {adding && <AddRepositoryDialog onClose={() => setAdding(false)} />}
    </PluginManager>
  );
}

function RepositoryCard({ repository }: { repository: RepositoryInfo }) {
  const remove = useMutation({
    ...pluginMutations.removeRepository(repository.id),
    meta: { notify: false },
  });

  return (
    <ListingCard
      icon={PackageIcon}
      title={repository.id}
      description={repository.url}
      problem={remove.error ? errorMessage(remove.error) : undefined}
      meta={
        <span className="flex min-w-0 items-center gap-1.5">
          {m['plugin.manager.repositories.signer']()}
          <Fingerprint value={repository.signer} />
        </span>
      }
      action={
        <ConfirmDialog
          trigger={
            <Button
              variant="ghost"
              size="icon-xs"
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
      }
    />
  );
}

function AddRepositoryDialog({ onClose }: { onClose: () => void }) {
  const inspect = useMutation({
    ...pluginMutations.inspectRepository(),
    meta: { notify: false },
  });
  const add = useMutation({
    ...pluginMutations.addRepository(),
    meta: { notify: false },
  });
  const [link, setLink] = useState('');
  const [preview, setPreview] = useState<RepositoryPreview>();
  const busy = inspect.isPending || add.isPending;

  const back = () => {
    setPreview(undefined);
    add.reset();
  };

  return (
    <AppDialog
      open
      onOpenChange={(open) => !open && !busy && onClose()}
      title={m['plugin.manager.repositories.add.title']()}
      description={
        preview
          ? m['plugin.manager.repositories.add.reviewDescription']()
          : m['plugin.manager.repositories.add.description']()
      }
    >
      <form
        className="flex min-h-0 flex-1 flex-col gap-4"
        onSubmit={(event) => {
          event.preventDefault();
          if (busy) return;
          if (preview) {
            add.mutate(
              { link, signer: preview.signer },
              { onSuccess: onClose },
            );
          } else if (link.trim()) {
            inspect.mutate(link.trim(), { onSuccess: setPreview });
          }
        }}
      >
        <DialogBody className="space-y-4">
          {preview ? (
            <RepositoryReview preview={preview} />
          ) : (
            <Field>
              <FieldLabel htmlFor="repository-link">
                {m['plugin.manager.repositories.add.link']()}
              </FieldLabel>
              <Input
                id="repository-link"
                value={link}
                autoFocus
                spellCheck={false}
                autoComplete="off"
                placeholder="https://example.com/plugins/index.json#key=RW…"
                className="font-mono"
                onChange={(event) => {
                  setLink(event.target.value);
                  inspect.reset();
                }}
              />
              <FieldDescription>
                {m['plugin.manager.repositories.add.linkHint']()}
              </FieldDescription>
            </Field>
          )}
          <PluginFault error={inspect.error ?? add.error} />
        </DialogBody>
        <DialogFooter>
          <Button
            type="button"
            variant="ghost"
            disabled={busy}
            onClick={preview ? back : onClose}
          >
            {preview ? m['app.action.back']() : m['app.action.cancel']()}
          </Button>
          <Button type="submit" disabled={busy || !link.trim()}>
            {busy ? (
              <Spinner />
            ) : preview ? (
              m['plugin.manager.repositories.add.trust']()
            ) : (
              m['plugin.manager.repositories.add.review']()
            )}
          </Button>
        </DialogFooter>
      </form>
    </AppDialog>
  );
}

function RepositoryReview({ preview }: { preview: RepositoryPreview }) {
  return (
    <div className="space-y-4">
      {preview.verified ? (
        <p className="flex items-center gap-2 text-xs text-muted-foreground">
          <SealCheckIcon className="size-4 shrink-0 text-ember" />
          {m['plugin.manager.repositories.add.verified']()}
        </p>
      ) : (
        <Notice
          message={m['plugin.manager.repositories.add.unverified']()}
          hint={m['plugin.manager.repositories.add.unverifiedHint']()}
        />
      )}
      <Facts
        rows={[
          [
            m['plugin.manager.repositories.add.id'](),
            <span key="id" className="font-mono">
              {preview.id}
            </span>,
          ],
          [
            m['plugin.manager.repositories.add.url'](),
            <span key="url" className="break-all font-mono">
              {preview.url}
            </span>,
          ],
          [
            m['plugin.manager.repositories.add.plugins'](),
            preview.plugins.toString(),
          ],
          [
            m['plugin.manager.repositories.signer'](),
            <Fingerprint key="signer" value={preview.signer} />,
          ],
        ]}
      />
    </div>
  );
}
