import { useMutation, useQuery } from '@tanstack/react-query';
import { useState } from 'react';
import type { GrantedPermission, PluginInfo } from '@/api';
import { Bone } from '@/components/layout/skeleton';
import { ConfirmDialog } from '@/components/ui/confirm-dialog';
import { Spinner } from '@/components/ui/spinner';
import { Switch } from '@/components/ui/switch';
import { useDelayedSpinner } from '@/hooks/use-delayed-spinner';
import { m } from '@/paraglide/messages.js';
import { pluginMutations, pluginQueries } from '@/queries/plugin';
import { dangerousFirst } from '../lib';
import { PluginFault } from './fault';
import { PermissionRow } from './permission';

export function PluginPermissions({ plugin }: { plugin: PluginInfo }) {
  const grant = useQuery(pluginQueries.grant(plugin.id));
  const change = useMutation({
    ...pluginMutations.setPermission(plugin.id),
    meta: { notify: false },
  });
  const spinner = useDelayedSpinner(change.isPending);
  const [revoking, setRevoking] = useState<GrantedPermission>();
  const name = plugin.name || plugin.id;

  return (
    <section className="max-w-xl space-y-2">
      <h2 className="font-heading text-xs font-semibold">
        {m['plugin.manager.grant.permissions.title']()}
      </h2>
      {grant.isPending ? (
        <Bone className="h-16" />
      ) : grant.data === undefined ? (
        <PluginFault error={grant.error} />
      ) : grant.data.grant.permissions.length === 0 ? (
        <p className="text-xs text-muted-foreground">
          {m['plugin.manager.grant.permissions.none']()}
        </p>
      ) : (
        <div className="divide-y divide-border border border-border">
          {dangerousFirst(grant.data.grant.permissions).map((permission) => (
            <PermissionRow
              key={permission.permission}
              permission={permission}
              action={
                permission.optional && (
                  <span className="flex items-center gap-2">
                    <span className="size-3.5">
                      {spinner &&
                        change.variables?.permission ===
                          permission.permission && (
                          <Spinner
                            aria-label={m['plugin.manager.pending']()}
                            className="size-3.5 text-muted-foreground"
                          />
                        )}
                    </span>
                    <Switch
                      checked={grant.data.granted.includes(
                        permission.permission,
                      )}
                      disabled={change.isPending}
                      aria-busy={
                        change.isPending &&
                        change.variables?.permission === permission.permission
                      }
                      aria-label={permission.prompt}
                      onCheckedChange={(on) =>
                        on
                          ? change.mutate({
                              permission: permission.permission,
                              granted: true,
                            })
                          : setRevoking(permission)
                      }
                    />
                  </span>
                )
              }
            />
          ))}
        </div>
      )}
      <PluginFault error={change.error} />
      <ConfirmDialog
        destructive
        open={revoking !== undefined}
        onOpenChange={(open) => !open && setRevoking(undefined)}
        title={m['plugin.manager.grant.revoke.title']({
          permission: revoking?.prompt ?? '',
        })}
        description={m['plugin.manager.grant.revoke.description']({ name })}
        confirmLabel={m['plugin.manager.grant.revoke.confirm']()}
        onConfirm={() =>
          revoking &&
          change.mutate({ permission: revoking.permission, granted: false })
        }
      />
    </section>
  );
}
