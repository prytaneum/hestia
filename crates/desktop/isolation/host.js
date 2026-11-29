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
  // A refused attempt never changes the count, so the deadline is what bounds waiting for a late command.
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
  const result = await new Promise((resolve, reject) => {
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
    frame.src = options.url;
    document.body.append(frame);
  });
  frame.remove();

  return { pageOrigin: location.origin, lent: key !== null, control, steps, result };
}
