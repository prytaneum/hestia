async (invokeKey, report) => {
  const message = JSON.stringify({
    cmd: 'canary',
    callback: 1,
    error: 2,
    payload: {},
    options: {},
    __TAURI_INVOKE_KEY__: invokeKey,
  });
  const post = async (url) => {
    const response = await fetch(url, {
      method: 'POST',
      headers: {
        'Content-Type': 'application/json',
        'Tauri-Callback': '1',
        'Tauri-Error': '2',
        'Tauri-Invoke-Key': invokeKey,
      },
      body: '{}',
    });
    return { status: response.status };
  };
  const paths = {
    'fetch ipc:': () => post('ipc://localhost/canary'),
    'fetch http://ipc.localhost': () => post('http://ipc.localhost/canary'),
    'window.ipc': window.ipc && (() => window.ipc.postMessage(message)),
    'webkit handler':
      window.webkit?.messageHandlers?.ipc && (() => window.webkit.messageHandlers.ipc.postMessage(message)),
    'chrome.webview': window.chrome?.webview && (() => window.chrome.webview.postMessage(message)),
  };
  for (const [name, send] of Object.entries(paths)) {
    const outcome = { present: Boolean(send) };
    if (send) {
      try {
        Object.assign(outcome, await send());
      } catch (error) {
        outcome.error = error.name;
      }
    }
    await report(name, outcome);
  }
}
