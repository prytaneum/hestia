import type { ReactNode } from 'react';
import type { GrantedPermission, PermissionScope, ScopeKind } from '@/api';
import { Badge } from '@/components/ui/badge';
import { cn } from '@/lib/utils';
import { m } from '@/paraglide/messages.js';
import { isDangerous } from '../lib';

const SCOPE = {
  hosts: m['plugin.manager.grant.scope.hosts'],
  paths: m['plugin.manager.grant.scope.paths'],
  endpoints: m['plugin.manager.grant.scope.endpoints'],
  programs: m['plugin.manager.grant.scope.programs'],
  jvm: m['plugin.manager.grant.scope.jvm'],
  entries: m['plugin.manager.grant.scope.entries'],
} as const satisfies Record<ScopeKind, () => string>;

function Scope({ scope }: { scope: PermissionScope }) {
  if (scope.values.length === 0 && scope.programs.length === 0) return null;
  return (
    <div className="space-y-1 text-[11px]">
      <div className="flex flex-wrap items-center gap-1.5">
        <span className="text-muted-foreground">{SCOPE[scope.kind]()}</span>
        {scope.values.map((value) => (
          <code key={value} className="bg-muted px-1.5 py-0.5">
            {value}
          </code>
        ))}
      </div>
      {scope.unhashed.length > 0 && (
        <p className="text-destructive">
          {m['plugin.manager.grant.unhashed']({
            hosts: scope.unhashed.join(', '),
          })}
        </p>
      )}
      {scope.programs.map((program) => (
        <div
          key={`${program.path} ${program.args.join(' ')}`}
          className="flex flex-wrap items-center gap-1.5"
        >
          <code className="bg-muted px-1.5 py-0.5">
            {[program.path, ...program.args].join(' ')}
          </code>
          {program.wrapper && (
            <Badge variant="destructive">
              {m['plugin.manager.grant.wrapper']()}
            </Badge>
          )}
        </div>
      ))}
    </div>
  );
}

export function PermissionRow({
  permission,
  action,
}: {
  permission: GrantedPermission;
  action?: ReactNode;
}) {
  return (
    <div
      className={cn(
        'flex items-start gap-4 px-3 py-2.5',
        isDangerous(permission) && 'border-l-2 border-destructive',
      )}
    >
      <div className="min-w-0 flex-1 space-y-1.5">
        <div className="flex flex-wrap items-center gap-2">
          <span className="text-xs font-medium">{permission.prompt}</span>
          {permission.tier === 'unrestricted' && (
            <Badge variant="destructive">
              {m['plugin.manager.grant.unrestricted']()}
            </Badge>
          )}
          {permission.optional && (
            <Badge variant="outline">
              {m['plugin.manager.grant.optional']()}
            </Badge>
          )}
          {permission.entries && (
            <Badge variant="outline">
              {m['plugin.manager.grant.takesEntries']()}
            </Badge>
          )}
        </div>
        <code className="block text-[11px] text-muted-foreground">
          {permission.permission}
        </code>
        {permission.scope && <Scope scope={permission.scope} />}
      </div>
      {action}
    </div>
  );
}
