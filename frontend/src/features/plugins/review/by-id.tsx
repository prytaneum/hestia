import { useMutation, useQuery } from '@tanstack/react-query';
import { useState } from 'react';
import type { Inspection, PluginReleaseParams } from '@/api';
import {
  AppDialog,
  DialogBody,
  DialogFooter,
} from '@/components/layout/dialog';
import { Button } from '@/components/ui/button';
import { Field, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@/components/ui/select';
import { Spinner } from '@/components/ui/spinner';
import { m } from '@/paraglide/messages.js';
import { pluginMutations, pluginQueries } from '@/queries/plugin';
import { PluginFault } from '../components';
import { GrantReview } from './review';

export function InstallById({ onClose }: { onClose: () => void }) {
  const repositories = useQuery(pluginQueries.repositories());
  const inspect = useMutation({
    ...pluginMutations.inspectRelease(),
    meta: { notify: false },
  });
  const install = useMutation({
    ...pluginMutations.installRelease(),
    meta: { notify: false },
  });
  const [chosen, setChosen] = useState('');
  const [id, setId] = useState('');
  const [version, setVersion] = useState('');
  const [reviewing, setReviewing] = useState<{
    release: PluginReleaseParams;
    inspection: Inspection;
  }>();

  const options = (repositories.data ?? []).map(({ id: value }) => ({
    value,
    label: value,
  }));
  const repository = chosen || options[0]?.value || '';
  const ready = repository !== '' && id.trim() !== '' && !inspect.isPending;

  if (reviewing) {
    return (
      <GrantReview
        inspection={reviewing.inspection}
        pending={install.isPending}
        error={install.error}
        onClose={onClose}
        onInstall={(choice) =>
          install.mutate(
            {
              release: reviewing.release,
              approvalDigest: reviewing.inspection.approvalDigest,
              choice,
            },
            { onSuccess: onClose },
          )
        }
      />
    );
  }

  return (
    <AppDialog
      open
      onOpenChange={(open) => !open && !inspect.isPending && onClose()}
      title={m['plugin.manager.install.byId.title']()}
      description={m['plugin.manager.install.byId.description']()}
    >
      <form
        className="flex min-h-0 flex-1 flex-col gap-4"
        onSubmit={(event) => {
          event.preventDefault();
          if (!ready) return;
          const release: PluginReleaseParams = {
            repository,
            id: id.trim(),
            ...(version.trim() && { version: version.trim() }),
          };
          inspect.mutate(release, {
            onSuccess: (inspection) => setReviewing({ release, inspection }),
          });
        }}
      >
        <DialogBody className="space-y-4">
          {repositories.isSuccess && options.length === 0 ? (
            <p className="text-xs text-muted-foreground">
              {m['plugin.manager.install.byId.noRepositories']()}
            </p>
          ) : (
            <>
              <Field>
                <FieldLabel htmlFor="install-plugin-repository">
                  {m['plugin.manager.install.byId.repository']()}
                </FieldLabel>
                <Select
                  items={options}
                  value={repository}
                  disabled={inspect.isPending}
                  onValueChange={(value) => setChosen(value ?? '')}
                >
                  <SelectTrigger id="install-plugin-repository">
                    <SelectValue />
                  </SelectTrigger>
                  <SelectContent>
                    {options.map((option) => (
                      <SelectItem key={option.value} value={option.value}>
                        {option.label}
                      </SelectItem>
                    ))}
                  </SelectContent>
                </Select>
              </Field>
              <Field>
                <FieldLabel htmlFor="install-plugin-id">
                  {m['plugin.manager.install.byId.id']()}
                </FieldLabel>
                <Input
                  id="install-plugin-id"
                  value={id}
                  disabled={inspect.isPending}
                  onChange={(event) => setId(event.target.value)}
                />
              </Field>
              <Field>
                <FieldLabel htmlFor="install-plugin-version">
                  {m['plugin.manager.install.byId.version']()}
                </FieldLabel>
                <Input
                  id="install-plugin-version"
                  value={version}
                  disabled={inspect.isPending}
                  placeholder={m['plugin.manager.install.byId.newest']()}
                  onChange={(event) => setVersion(event.target.value)}
                />
              </Field>
            </>
          )}
          <PluginFault error={inspect.error ?? repositories.error} />
        </DialogBody>
        <DialogFooter>
          <Button
            type="button"
            variant="ghost"
            disabled={inspect.isPending}
            onClick={onClose}
          >
            {m['app.action.cancel']()}
          </Button>
          <Button type="submit" disabled={!ready}>
            {inspect.isPending ? (
              <Spinner />
            ) : (
              m['plugin.manager.install.byId.submit']()
            )}
          </Button>
        </DialogFooter>
      </form>
    </AppDialog>
  );
}
