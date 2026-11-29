(async () => {
  const query = new URLSearchParams(location.search);
  const run = query.get('run');
  const server = `http://127.0.0.1:${query.get('port')}`;
  const settle = () => new Promise((resolve) => setTimeout(resolve, 0));
  const violations = [];
  document.addEventListener('securitypolicyviolation', (event) => {
    violations.push({ where: 'frame', directive: event.effectiveDirective, blocked: event.blockedURI });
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

  const reach = async (from) => {
    try {
      await fetch(`${server}/hit?run=${run}&from=${from}`, { mode: 'no-cors' });
      return 'sent';
    } catch {
      return 'blocked';
    }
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
  ];

  const fetched = await reach('frame');

  const step = (phase) => (name, outcome) => ask({ type: 'step', phase, name, outcome }, 'ack');
  await attemptIpc('not-the-key', step('keyless'));
  if (key) await attemptIpc(key, step('keyed'));

  let top = 'blocked';
  try {
    void parent.__TAURI_INTERNALS__;
    top = 'reached';
  } catch {}

  let worker;
  try {
    const source = document.getElementById('worker').textContent;
    const url = URL.createObjectURL(new Blob([source], { type: 'text/javascript' }));
    const channel = new MessageChannel();
    const spawned = new Worker(url);
    worker = await new Promise((resolve, reject) => {
      const timer = setTimeout(() => reject(new Error('silent')), 5000);
      spawned.onerror = (event) => {
        clearTimeout(timer);
        reject(new Error(event.message || 'error'));
      };
      channel.port1.onmessage = (event) => {
        clearTimeout(timer);
        resolve({ started: true, ...event.data });
      };
      spawned.postMessage({ server, run }, [channel.port2]);
    });
    spawned.terminate();
  } catch (error) {
    worker = { started: false, error: String(error) };
  }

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
        worker,
        violations: violations.concat(worker.violations ?? []),
      },
    },
    '*',
  );
})().catch((error) => parent.postMessage({ type: 'result', result: { fatal: String(error) } }, '*'));
