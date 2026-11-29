import { readFileSync } from 'node:fs';

const config = JSON.parse(readFileSync(new URL('../tauri.conf.json', import.meta.url), 'utf8'));
const sources = 'hestia-fixture: http://hestia-fixture.localhost';
const { csp, devCsp } = config.app.security;

const allowFrames = (policy: string) =>
  /(^|;)\s*frame-src\b/.test(policy)
    ? policy.replace(/(frame-src[^;]*)/, `$1 ${sources}`)
    : `${policy}; frame-src ${sources}`;

console.log(
  JSON.stringify({
    bundle: { externalBin: [], resources: [] },
    app: { security: { csp: allowFrames(csp), devCsp: allowFrames(devCsp) } },
  }),
);
