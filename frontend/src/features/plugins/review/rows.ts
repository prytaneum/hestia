import type {
  GrantedPermission,
  GrantedSchedule,
  Inspection,
  SignerInfo,
  WarningInfo,
} from '@/api';
import { dangerousFirst } from '../lib';

export interface Rows {
  id: string;
  name: string;
  version: string;
  permissions: GrantedPermission[];
  schedules: GrantedSchedule[];
  needs: string[];
  warnings: WarningInfo[];
}

export interface ReviewRows extends Rows {
  plan: Rows[];
}

function rowsOf(inspection: Inspection): Rows {
  const { grant } = inspection;
  return {
    id: inspection.id,
    name: inspection.name || inspection.id,
    version: inspection.version,
    permissions: dangerousFirst(grant.permissions),
    schedules: grant.schedules,
    needs: [
      ...grant.requires,
      ...grant.dependencies.map(({ id, range }) => `${id} ${range}`.trim()),
    ],
    warnings: inspection.warnings,
  };
}

export function reviewRows(inspection: Inspection): ReviewRows {
  return { ...rowsOf(inspection), plan: inspection.plan.map(rowsOf) };
}

export function takesEntries(
  permissions: readonly GrantedPermission[],
  chosen: readonly string[],
): boolean {
  return permissions.some(
    (permission) =>
      permission.entries &&
      (!permission.optional || chosen.includes(permission.permission)),
  );
}

export function isFirstFromAuthor(
  signer: SignerInfo | undefined,
  knownFingerprints: readonly string[],
): boolean {
  return (
    signer !== undefined && !knownFingerprints.includes(signer.fingerprint)
  );
}
