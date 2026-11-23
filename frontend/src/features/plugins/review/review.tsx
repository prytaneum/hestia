import { useState } from 'react';
import type { Choice, EntryScope, Inspection } from '@/api';
import { AppDialog, DialogBody, DialogFooter } from '@/components/dialog';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { Spinner } from '@/components/ui/spinner';
import { WarningNotice } from '@/components/warning-notice';
import { m } from '@/paraglide/messages.js';
import { EntryPicker, PermissionRow, PluginFault } from '../components';
import { ReviewMembers } from './members';
import { reviewRows, takesEntries } from './rows';
import { ReviewSigner } from './signer';

const NO_ENTRIES: EntryScope = { all: false, ids: [] };

export function GrantReview({
  inspection,
  listingName,
  pending,
  error,
  onInstall,
  onClose,
}: {
  inspection: Inspection;
  listingName?: string;
  pending: boolean;
  error: unknown;
  onInstall: (choice: Choice) => void;
  onClose: () => void;
}) {
  const rows = reviewRows(inspection);
  const [optional, setOptional] = useState<string[]>([]);
  const [entries, setEntries] = useState(NO_ENTRIES);
  const asksEntries = takesEntries(rows.permissions, optional);

  return (
    <AppDialog
      open
      onOpenChange={(open) => !open && !pending && onClose()}
      size="xl"
      title={m['plugin.manager.review.title']({
        name: rows.name,
        version: rows.version,
      })}
      description={m['plugin.manager.review.description']({ id: rows.id })}
    >
      <form
        className="flex min-h-0 flex-1 flex-col gap-4"
        onSubmit={(event) => {
          event.preventDefault();
          if (pending) return;
          onInstall({
            optional,
            entries: asksEntries ? entries : NO_ENTRIES,
          });
        }}
      >
        <DialogBody className="space-y-4">
          <ReviewSigner inspection={inspection} listingName={listingName} />
          <WarningNotice warnings={rows.warnings} />
          <section className="space-y-2">
            <h3 className="font-heading text-xs font-semibold">
              {m['plugin.manager.grant.permissions.title']()}
            </h3>
            {rows.permissions.some((permission) => permission.optional) && (
              <p className="text-xs text-muted-foreground">
                {m['plugin.manager.review.optionalNote']()}
              </p>
            )}
            {rows.permissions.length === 0 ? (
              <p className="text-xs text-muted-foreground">
                {m['plugin.manager.grant.permissions.none']()}
              </p>
            ) : (
              <div className="divide-y divide-border border border-border">
                {rows.permissions.map((permission) => (
                  <PermissionRow
                    key={permission.permission}
                    permission={permission}
                    action={
                      permission.optional && (
                        <Checkbox
                          checked={optional.includes(permission.permission)}
                          disabled={pending}
                          aria-label={m['plugin.manager.review.allow']({
                            permission: permission.prompt,
                          })}
                          onCheckedChange={(on) =>
                            setOptional((held) =>
                              on
                                ? [...held, permission.permission]
                                : held.filter(
                                    (name) => name !== permission.permission,
                                  ),
                            )
                          }
                        />
                      )
                    }
                  />
                ))}
              </div>
            )}
          </section>
          {asksEntries && (
            <section className="space-y-2">
              <h3 className="font-heading text-xs font-semibold">
                {m['plugin.manager.grant.entries.title']()}
              </h3>
              <p className="text-xs text-muted-foreground">
                {m['plugin.manager.review.entries']()}
              </p>
              <EntryPicker
                scope={entries}
                disabled={pending}
                onChange={setEntries}
              />
            </section>
          )}
          {rows.schedules.length > 0 && (
            <section className="space-y-2">
              <h3 className="font-heading text-xs font-semibold">
                {m['plugin.manager.review.schedules']()}
              </h3>
              <ul className="space-y-1 text-xs">
                {rows.schedules.map((schedule) => (
                  <li key={schedule.id}>
                    <code className="break-all">{schedule.id}</code>{' '}
                    {m['plugin.manager.review.every']({
                      every: schedule.every,
                    })}
                  </li>
                ))}
              </ul>
            </section>
          )}
          {rows.needs.length > 0 && (
            <section className="space-y-2">
              <h3 className="font-heading text-xs font-semibold">
                {m['plugin.manager.review.needs']()}
              </h3>
              <p className="flex flex-wrap gap-1.5 text-xs">
                {rows.needs.map((need) => (
                  <code key={need} className="break-all bg-muted px-1.5 py-0.5">
                    {need}
                  </code>
                ))}
              </p>
            </section>
          )}
          <ReviewMembers members={rows.plan} name={rows.name} />
          <PluginFault error={error} />
        </DialogBody>
        <DialogFooter>
          <Button
            type="button"
            variant="ghost"
            disabled={pending}
            onClick={onClose}
          >
            {m['app.action.cancel']()}
          </Button>
          <Button type="submit" disabled={pending}>
            {pending ? <Spinner /> : m['plugin.manager.review.install']()}
          </Button>
        </DialogFooter>
      </form>
    </AppDialog>
  );
}
