import { WarningNotice } from '@/components/warning-notice';
import { m } from '@/paraglide/messages.js';
import { PermissionRow } from '../components';
import type { Rows } from './rows';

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
        </div>
      ))}
    </section>
  );
}
