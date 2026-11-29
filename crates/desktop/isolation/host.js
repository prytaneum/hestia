async (options) => {
  const { invoke } = window.__TAURI_INTERNALS__;

  const lent = {};
  const nativeFetch = window.fetch;
  window.fetch = (input, init) => {
    const url = String(input instanceof Request ? input.url : input);
    if (/^(ipc:|http:\/\/ipc\.localhost)/.test(url)) {
      lent.headers = Object.fromEntries(new Headers(init?.headers ?? (input instanceof Request ? input.headers : undefined)));
    }
    return nativeFetch.call(window, input, init);
  };
  try {
    await invoke('canary_count');
  } finally {
    window.fetch = nativeFetch;
  }

  await invoke('canary');
  const before = await invoke('canary_count');

  const frame = document.createElement('iframe');
  frame.hidden = true;
  frame.setAttribute('sandbox', options.sandbox);
  const result = await new Promise((resolve, reject) => {
    const timer = setTimeout(() => reject(new Error('the frame never answered: is its scheme in the CSP frame-src?')), options.timeout);
    addEventListener('message', function listen(event) {
      if (event.source !== frame.contentWindow) return;
      if (event.data?.type === 'ready') {
        event.source.postMessage({ type: 'lend', lent }, '*');
      } else if (event.data?.type === 'result') {
        clearTimeout(timer);
        removeEventListener('message', listen);
        resolve(event.data.result);
      }
    });
    frame.src = options.url;
    document.body.append(frame);
  });
  frame.remove();

  return { pageOrigin: location.origin, before, after: await invoke('canary_count'), result };
}
