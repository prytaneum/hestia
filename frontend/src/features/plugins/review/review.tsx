import { useState } from 'react';
import type { Choice, EntryScope, GrantAdditions, Inspection } from '@/api';
import { WarningNotice } from '@/components/display/warning-notice';
import {
  AppDialog,
  DialogBody,
  DialogFooter,
} from '@/components/layout/dialog';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { Spinner } from '@/components/ui/spinner';
import { m } from '@/paraglide/messages.js';
import { EntryPicker, PermissionRow, PluginFault } from '../components';
import { ReviewAdded, ReviewNewOptional } from './added';
import { ReviewNeeds, ReviewSchedules } from './details';
import { MembersSummary, ReviewMembers } from './members';
import { reviewRows, takesEntries } from './rows';
import { ReviewSigner } from './signer';

const NO_ENTRIES: EntryScope = { all: false, ids: [] };

export interface UpdateReview {
  installed: string;
  added: GrantAdditions;
  entries: EntryScope | undefined;
  onApply: (entries: EntryScope | undefined) => void;
}

type GrantReviewProps = {
  inspection: Inspection;
  listingName?: string;
  pending: boolean;
  error: unknown;
  onClose: () => void;
} & (
  | { update: UpdateReview; onInstall?: never }
  | { update?: undefined; onInstall: (choice: Choice) => void }
);

export function GrantReview({
  inspection,
  listingName,
  update,
  pending,
  error,
  onInstall,
  onClose,
}: GrantReviewProps) {
  const rows = reviewRows(inspection);
  const [optional, setOptional] = useState<string[]>([]);
  const [entries, setEntries] = useState(update?.entries ?? NO_ENTRIES);
  const asksEntries = update
    ? takesEntries(update.added.permissions, [])
    : takesEntries(rows.permissions, optional);

  return (
    <AppDialog
      open
      onOpenChange={(open) => !open && !pending && onClose()}
      size="xl"
      title={
        update
          ? m['plugin.manager.updates.review.title']({
              name: rows.name,
              installed: update.installed,
              version: rows.version,
            })
          : m['plugin.manager.review.title']({
              name: rows.name,
              version: rows.version,
            })
      }
      description={
        update
          ? m['plugin.manager.updates.review.description']({ id: rows.id })
          : m['plugin.manager.review.description']({ id: rows.id })
      }
    >
      <form
        className="flex min-h-0 flex-1 flex-col gap-4"
        onSubmit={(event) => {
          event.preventDefault();
          if (pending) return;
          if (update) {
            update.onApply(asksEntries ? entries : undefined);
            return;
          }
          onInstall({
            optional,
            entries: asksEntries ? entries : NO_ENTRIES,
          });
        }}
      >
        <DialogBody className="space-y-4">
          <ReviewSigner inspection={inspection} listingName={listingName} />
          <MembersSummary members={rows.plan} />
          <WarningNotice warnings={rows.warnings} />
          {update && <ReviewAdded added={update.added} />}
          {update && <ReviewNewOptional added={update.added} />}
          <section className="space-y-2">
            <h3 className="font-heading text-xs font-semibold">
              {m['plugin.manager.grant.permissions.title']()}
            </h3>
            {!update &&
              rows.permissions.some((permission) => permission.optional) && (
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
                      !update &&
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
            {update &&
              rows.permissions.some((permission) => permission.optional) && (
                <p className="text-xs text-muted-foreground">
                  {m['plugin.manager.updates.review.optionalKept']()}
                </p>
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
              <ReviewSchedules schedules={rows.schedules} />
            </section>
          )}
          {rows.needs.length > 0 && (
            <section className="space-y-2">
              <h3 className="font-heading text-xs font-semibold">
                {m['plugin.manager.review.needs']()}
              </h3>
              <ReviewNeeds needs={rows.needs} />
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
            {pending ? (
              <Spinner />
            ) : update ? (
              m['plugin.manager.updates.review.apply']()
            ) : (
              m['plugin.manager.review.install']()
            )}
          </Button>
        </DialogFooter>
      </form>
    </AppDialog>
  );
}
