import { WarningNotice } from '@/components/display/warning-notice';
import { Badge } from '@/components/ui/badge';
import { m } from '@/paraglide/messages.js';
import { PermissionRow } from '../components';
import { isDangerous } from '../lib';
import { ReviewNeeds, ReviewSchedules } from './details';
import type { Rows } from './rows';

export function MembersSummary({ members }: { members: Rows[] }) {
  if (members.length === 0) return null;
  const dangerous = members.some((member) =>
    member.permissions.some(isDangerous),
  );
  return (
    <p className="flex flex-wrap items-center gap-2 text-xs font-medium">
      {members.length === 1
        ? m['plugin.manager.review.members.summaryOne']()
        : m['plugin.manager.review.members.summaryMany']({
            count: members.length,
          })}
      {dangerous && (
        <Badge variant="destructive">
          {m['plugin.manager.review.members.dangerous']()}
        </Badge>
      )}
    </p>
  );
}

export function ReviewMembers({
  members,
  name,
}: {
  members: Rows[];
  name: string;
}) {
  if (members.length === 0) return null;
  return (
    <section className="space-y-2">
      <h3 className="font-heading text-xs font-semibold">
        {m['plugin.manager.review.members.title']()}
      </h3>
      <p className="text-xs text-muted-foreground">
        {m['plugin.manager.review.members.note']({ name })}
      </p>
      {members.map((member) => (
        <div
          key={member.id}
          className="divide-y divide-border border border-border"
        >
          <p className="flex flex-wrap items-baseline gap-2 px-3 py-2 text-xs font-medium">
            {member.name}
            <code className="font-normal text-muted-foreground">
              {member.version}
            </code>
          </p>
          <WarningNotice warnings={member.warnings} className="p-2" />
          {member.permissions.map((permission) => (
            <PermissionRow
              key={permission.permission}
              permission={permission}
            />
          ))}
          {member.schedules.length > 0 && (
            <div className="space-y-1 px-3 py-2.5">
              <p className="text-xs text-muted-foreground">
                {m['plugin.manager.review.schedules']()}
              </p>
              <ReviewSchedules schedules={member.schedules} />
            </div>
          )}
          {member.needs.length > 0 && (
            <div className="space-y-1 px-3 py-2.5">
              <p className="text-xs text-muted-foreground">
                {m['plugin.manager.review.needs']()}
              </p>
              <ReviewNeeds needs={member.needs} />
            </div>
          )}
        </div>
      ))}
    </section>
  );
}
