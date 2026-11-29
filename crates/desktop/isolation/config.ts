const config = await Bun.file(new URL('../tauri.conf.json', import.meta.url)).json();
const frameSrc = 'frame-src hestia-fixture: http://hestia-fixture.localhost';
const { csp, devCsp } = config.app.security;

console.log(
  JSON.stringify({
    bundle: { externalBin: [], resources: [] },
    app: { security: { csp: `${csp}; ${frameSrc}`, devCsp: `${devCsp}; ${frameSrc}` } },
  }),
);
