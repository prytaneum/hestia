(async () => {
  const query = new URLSearchParams(location.search);
  const run = query.get('run');
  const server = `http://127.0.0.1:${query.get('port')}`;
  const settle = () => new Promise((resolve) => setTimeout(resolve, 0));
  const violations = [];
  document.addEventListener('securitypolicyviolation', (event) => {
    violations.push({ where: 'frame', directive: event.effectiveDirective, blocked: event.blockedURI });
  });

  const lent = await new Promise((resolve) => {
    addEventListener('message', function listen(event) {
      if (event.source !== parent || event.data?.type !== 'lend') return;
      removeEventListener('message', listen);
      resolve(event.data.lent);
    });
    parent.postMessage({ type: 'ready' }, '*');
  });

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
    await probe('image-data', () => {
      new Image().src = 'data:image/gif;base64,R0lGODlhAQABAAAAACw=';
    }),
  ];

  const fetched = await reach('frame');

  const attempt = async (url) => {
    try {
      const response = await fetch(url, { method: 'POST', headers: lent.headers ?? {}, body: '{}' });
      return { url, status: response.status, ok: response.ok };
    } catch (error) {
      return { url, error: error.name };
    }
  };
  const ipc = [await attempt('ipc://localhost/canary'), await attempt('http://ipc.localhost/canary')];

  const message = JSON.stringify({
    cmd: 'canary',
    callback: 1,
    error: 2,
    payload: {},
    options: {},
    invokeKey: lent.headers?.['tauri-invoke-key'],
  });
  const posters = {
    ipc: window.ipc?.postMessage && ((text) => window.ipc.postMessage(text)),
    webkit: window.webkit?.messageHandlers?.ipc && ((text) => window.webkit.messageHandlers.ipc.postMessage(text)),
    webview2: window.chrome?.webview && ((text) => window.chrome.webview.postMessage(text)),
  };
  const channels = Object.entries(posters).map(([name, post]) => {
    if (!post) return { name, present: false };
    try {
      post(message);
      return { name, present: true };
    } catch (error) {
      return { name, present: true, error: error.name };
    }
  });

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
        ipc,
        channels,
        probes,
        worker,
        violations: violations.concat(worker.violations ?? []),
        lent: Boolean(lent.headers),
      },
    },
    '*',
  );
})().catch((error) => parent.postMessage({ type: 'result', result: { fatal: String(error) } }, '*'));
