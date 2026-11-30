import type { Hello } from './protocol';
import { KERNEL_VERSION, UI_VERSION } from './version';

const packages: Record<string, string> = { 'hestia:kernel': KERNEL_VERSION };

export function declarePackage(name: string, version: string) {
  packages[name] = version;
}

export const hello = (): Hello => ({
  ui: UI_VERSION,
  packages: { ...packages },
});

export type Verdict = { ok: true } | { ok: false; reason: string };

const LINE = /^0\.(\d+)\.(\d+)$/;

function serves(host: string, bundle: string) {
  const served = LINE.exec(host);
  const built = LINE.exec(bundle);
  if (!served || !built || served[1] !== built[1]) return false;
  return built[1] === '0'
    ? served[2] === built[2]
    : Number(served[2]) >= Number(built[2]);
}

/** A bundle runs on a host that serves the same `0.y` line at a patch at or above the bundle's. */
export function accept(bundle: Hello, host: Hello): Verdict {
  if (!serves(host.ui, bundle.ui)) {
    return {
      ok: false,
      reason: `the module was built for @hestia/ui ${bundle.ui} and this Hestia serves ${host.ui}: rebuild it or update Hestia`,
    };
  }
  for (const [name, version] of Object.entries(bundle.packages)) {
    const served = host.packages[name];
    if (served === undefined || !serves(served, version)) {
      return {
        ok: false,
        reason: `the module was built for ${name} ${version} and this Hestia serves ${served ?? 'no such package'}: rebuild it or update Hestia`,
      };
    }
  }
  return { ok: true };
}
