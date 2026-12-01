async (options, attemptIpc) => {
  const { invoke } = window.__TAURI_INTERNALS__;

  let key = null;
  const nativeFetch = window.fetch;
  window.fetch = (input, init) => {
    const url = String(input instanceof Request ? input.url : input);
    if (/^(ipc:|http:\/\/ipc\.localhost)/.test(url)) {
      const headers = new Headers(init?.headers ?? (input instanceof Request ? input.headers : undefined));
      key = headers.get('tauri-invoke-key');
    }
    return nativeFetch.call(window, input, init);
  };
  try {
    await invoke('canary_count');
  } finally {
    window.fetch = nativeFetch;
  }

  let known = await invoke('canary_count');
  const rose = async () => {
    const deadline = Date.now() + options.settle;
    for (;;) {
      const count = await invoke('canary_count');
      if (count > known) {
        known = count;
        return true;
      }
      if (Date.now() >= deadline) return false;
      await new Promise((resolve) => setTimeout(resolve, 50));
    }
  };

  await invoke('canary');
  const control = { invoke: { present: true, ran: await rose() } };
  if (key) {
    await attemptIpc(key, async (name, outcome) => {
      control[name] = { ...outcome, ran: outcome.present && (await rose()) };
    });
  }

  const steps = [];
  const frame = document.createElement('iframe');
  frame.hidden = true;
  frame.setAttribute('sandbox', options.sandbox);
  const probed = new Promise((resolve, reject) => {
    const timer = setTimeout(
      () => reject(new Error('the frame never answered: is its scheme in the CSP frame-src?')),
      options.timeout,
    );
    addEventListener('message', function listen(event) {
      if (event.source !== frame.contentWindow) return;
      const { type, phase, name, outcome } = event.data ?? {};
      if (type === 'ready') {
        event.source.postMessage({ type: 'lend', key }, '*');
      } else if (type === 'step') {
        (outcome.present ? rose() : Promise.resolve(false)).then((ran) => {
          steps.push({ phase, name, outcome, ran });
          event.source.postMessage({ type: 'ack' }, '*');
        });
      } else if (type === 'result') {
        clearTimeout(timer);
        removeEventListener('message', listen);
        resolve(event.data.result);
      }
    });
  });
  const loaded = new Promise((resolve) => frame.addEventListener('load', () => resolve(performance.now()), { once: true }));
  const created = performance.now();
  frame.src = options.url;
  document.body.append(frame);
  const result = await probed;
  const loadMs = (await loaded) - created;

  const drawn = { hello: null, crashed: null, failed: null, elements: [], texts: [] };
  const visit = (node) => {
    if (node.type === 1) {
      drawn.elements.push(node.element);
      node.children?.forEach(visit);
    } else if (node.type === 3) {
      drawn.texts.push(node.data);
    }
  };
  const toFrame = new MessageChannel();
  const toWorker = new MessageChannel();
  let started = 0;
  let firstRenderMs = null;
  const settled = new Promise((resolve) => {
    const timer = setTimeout(resolve, options.render);
    toFrame.port1.onmessage = ({ data }) => {
      if (data?.type !== 'crashed') return;
      drawn.crashed = data.message;
      clearTimeout(timer);
      resolve();
    };
    toWorker.port1.onmessage = ({ data }) => {
      if (data.type === 'hello') {
        drawn.hello = data.hello;
        toWorker.port1.postMessage({ type: 'render', root: 'smoke', kind: 'page', id: 'smoke', entry: null });
      } else if (data.type === 'failed') {
        drawn.failed = data.reason;
      } else if (data.type === 'mutate') {
        firstRenderMs ??= performance.now() - started;
        for (const record of data.records) {
          if (record[0] === 0) visit(record[2]);
          else if (record[0] === 2) drawn.texts.push(record[2]);
        }
        if (drawn.texts.some((text) => text.startsWith('{'))) {
          clearTimeout(timer);
          resolve();
        }
      }
    };
  });
  frame.contentWindow.postMessage({ type: 'init' }, '*', [toFrame.port2]);
  started = performance.now();
  toFrame.port1.postMessage({ type: 'start', environment: options.environment }, [toWorker.port2]);
  await settled;
  window.__isolationFinish = async () => {
    toFrame.port1.postMessage({ type: 'terminate' });
    toWorker.port1.close();
    const ran = await rose();
    frame.remove();
    return ran;
  };

  return {
    pageOrigin: location.origin,
    lent: key !== null,
    control,
    steps,
    result,
    worker: { ...drawn, ran: false, loadMs, firstRenderMs },
  };
}
