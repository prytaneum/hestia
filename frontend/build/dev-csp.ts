import { readFileSync } from 'node:fs';
import { join } from 'node:path';

const CONFIG = join(
  import.meta.dirname,
  '../../crates/desktop/tauri.conf.json',
);

/**
 * The policy the desktop's `devCsp` names. Tauri does not apply it to a page served from `devUrl`,
 * so the dev server sends it itself and the app is held to the same `frame-src` as a release build.
 */
export function devCsp(): string {
  const csp = JSON.parse(readFileSync(CONFIG, 'utf8'))?.app?.security?.devCsp;
  if (typeof csp !== 'string' || csp === '') {
    throw new Error(`${CONFIG} has no app.security.devCsp`);
  }
  return csp;
}
