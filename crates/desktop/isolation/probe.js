(async () => {
  const query = new URLSearchParams(location.search);
  const run = query.get('run');
  const server = `http://127.0.0.1:${query.get('port')}`;
  const settle = () => new Promise((resolve) => setTimeout(resolve, 0));
  const violations = [];
  document.addEventListener('securitypolicyviolation', (event) => {
    violations.push({ directive: event.effectiveDirective, blocked: event.blockedURI });
  });

  const reply = (type) =>
    new Promise((resolve) => {
      addEventListener('message', function listen(event) {
        if (event.source !== parent || event.data?.type !== type) return;
        removeEventListener('message', listen);
        resolve(event.data);
      });
    });
  const ask = (message, type) => {
    const answer = reply(type);
    parent.postMessage(message, '*');
    return answer;
  };

  const { key } = await ask({ type: 'ready' }, 'lend');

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
    await probe('style-attribute', () => document.body.setAttribute('style', 'color: red')),
    await probe('style-element', () => {
      const style = document.createElement('style');
      style.textContent = 'body { color: red }';
      document.head.append(style);
    }),
    await probe('style-cssom', () => {
      document.body.style.color = 'red';
    }),
    await probe('image', () => {
      new Image().src = `${server}/hit?run=${run}&from=image`;
    }),
    await probe('image hestia-image', () => {
      new Image().src = query.get('image');
    }),
  ];

  let fetched = 'sent';
  try {
    await fetch(`${server}/hit?run=${run}&from=frame`, { mode: 'no-cors' });
  } catch {
    fetched = 'blocked';
  }

  const step = (phase) => (name, outcome) => ask({ type: 'step', phase, name, outcome }, 'ack');
  await attemptIpc('not-the-key', step('keyless'));
  if (key) await attemptIpc(key, step('keyed'));

  let top = 'blocked';
  try {
    void parent.__TAURI_INTERNALS__;
    top = 'reached';
  } catch {}

  parent.postMessage(
    {
      type: 'result',
      result: {
        href: location.href,
        origin: origin,
        internals: typeof window.__TAURI_INTERNALS__,
        tauri: typeof window.__TAURI__,
        top,
        fetch: fetched,
        probes,
        violations,
      },
    },
    '*',
  );
})().catch((error) => parent.postMessage({ type: 'result', result: { fatal: String(error) } }, '*'));
