import type { GrantedPermission } from '@/api';

export function isDangerous(permission: GrantedPermission): boolean {
  return (
    permission.tier === 'unrestricted' ||
    (permission.scope?.programs.some((program) => program.wrapper) ?? false)
  );
}

export function dangerousFirst(
  permissions: GrantedPermission[],
): GrantedPermission[] {
  return [...permissions].sort(
    (a, b) => Number(isDangerous(b)) - Number(isDangerous(a)),
  );
}
