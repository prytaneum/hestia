const violations = [];
self.addEventListener('securitypolicyviolation', (event) => {
  violations.push({ where: 'worker', directive: event.effectiveDirective, blocked: event.blockedURI });
});
const settle = () => new Promise((resolve) => setTimeout(resolve, 0));

self.onmessage = async ({ data, ports: [port] }) => {
  const probe = async (name, action) => {
    const seen = violations.length;
    let threw = null;
    try {
      await action();
    } catch (error) {
      threw = error.name;
    }
    await settle();
    await settle();
    return { name, threw, directives: violations.slice(seen).map((entry) => entry.directive) };
  };

  const probes = [
    await probe('eval', () => (0, eval)('1')),
    await probe('new-function', () => new Function('return 1')()),
    await probe('dynamic-import', () =>
      import(URL.createObjectURL(new Blob(['export default 1'], { type: 'text/javascript' }))),
    ),
  ];

  let fetched = 'sent';
  try {
    await fetch(`${data.server}/hit?run=${data.run}&from=worker`, { mode: 'no-cors' });
  } catch {
    fetched = 'blocked';
  }

  port.postMessage({
    internals: typeof self.__TAURI_INTERNALS__,
    origin: String(self.origin),
    fetch: fetched,
    probes,
    violations,
  });
};
