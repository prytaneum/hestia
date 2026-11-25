import type { ReactNode } from 'react';
import type { GrantAdditions } from '@/api';
import { Badge } from '@/components/ui/badge';
import { m } from '@/paraglide/messages.js';
import { PermissionRow } from '../components';
import { dangerousFirst } from '../lib';
import { ReviewNeeds, ReviewSchedules } from './details';
import { needsOf } from './rows';

function Caption({ label, children }: { label: string; children: ReactNode }) {
  return (
    <div className="space-y-1">
      <p className="text-xs text-muted-foreground">{label}</p>
      {children}
    </div>
  );
}

export function ReviewAdded({ added }: { added: GrantAdditions }) {
  const needs = needsOf(added.requires, added.dependencies);
  const empty =
    added.permissions.length +
      needs.length +
      added.contributes.length +
      added.schedules.length ===
    0;
  if (empty) return null;
  return (
    <section className="space-y-2">
      <h3 className="font-heading text-xs font-semibold">
        {m['plugin.manager.updates.review.added']()}
      </h3>
      <p className="text-xs text-muted-foreground">
        {m['plugin.manager.updates.review.addedNote']()}
      </p>
      {added.permissions.length > 0 && (
        <div className="divide-y divide-border border border-border">
          {dangerousFirst(added.permissions).map((permission) => (
            <PermissionRow
              key={permission.permission}
              permission={permission}
              action={
                permission.optional && (
                  <Badge variant="outline">
                    {m['plugin.manager.updates.review.startsOff']()}
                  </Badge>
                )
              }
            />
          ))}
        </div>
      )}
      {needs.length > 0 && (
        <Caption label={m['plugin.manager.review.needs']()}>
          <ReviewNeeds needs={needs} />
        </Caption>
      )}
      {added.contributes.length > 0 && (
        <Caption label={m['plugin.manager.updates.review.contributes']()}>
          <ReviewNeeds needs={added.contributes} />
        </Caption>
      )}
      {added.schedules.length > 0 && (
        <Caption label={m['plugin.manager.review.schedules']()}>
          <ReviewSchedules schedules={added.schedules} />
        </Caption>
      )}
    </section>
  );
}

export function ReviewNewOptional({ added }: { added: GrantAdditions }) {
  if (added.newOptional.length === 0) return null;
  return (
    <section className="space-y-2">
      <p className="text-xs text-muted-foreground">
        {m['plugin.manager.updates.review.declined']()}
      </p>
      <div className="divide-y divide-border border border-border">
        {added.newOptional.map((permission) => (
          <PermissionRow key={permission.permission} permission={permission} />
        ))}
      </div>
    </section>
  );
}
