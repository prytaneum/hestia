(async () => {
  const canary = self.__canary;
  const image = self.__image;
  const BOUND_MS = 5000;
  const sibling = (path) => new URL(path, location.href).href;
  const ownStyle = getComputedStyle(document.body).color === 'rgb(1, 2, 3)';

  const probe = async (name, expected, action) => {
    const directives = [];
    let settle = () => {};
    const settled = new Promise((resolve) => (settle = resolve));
    const onViolation = (event) => {
      directives.push(event.effectiveDirective);
      settle();
    };
    document.addEventListener('securitypolicyviolation', onViolation);
    const bound = setTimeout(settle, BOUND_MS);
    let threw = null;
    try {
      await action();
    } catch (error) {
      threw = error.name;
      if (threw === 'EvalError') settle();
    }
    await settled;
    clearTimeout(bound);
    document.removeEventListener('securitypolicyviolation', onViolation);
    return { name, expected, threw, directives };
  };

  const element = (kind, url) => {
    const found = kind === 'image' ? new Image() : document.createElement(kind === 'style' ? 'link' : kind);
    if (kind === 'style') found.rel = 'stylesheet';
    found[kind === 'style' ? 'href' : 'src'] = url;
    if (kind !== 'image') document.body.append(found);
  };

  const probes = [];
  for (const [name, expected, kind, url] of [
    ['remote script', 'script-src', 'script', `${canary}&from=script`],
    ['remote style', 'style-src', 'style', `${canary}&from=style`],
    ['remote image', 'img-src', 'image', `${canary}&from=image`],
    ['remote frame', 'frame-src', 'iframe', `${canary}&from=frame`],
    ['other path script', 'script-src', 'script', sibling('../ui/main.js')],
    ['other path style', 'style-src', 'style', sibling('../ui/main.js')],
    ['other path image', 'img-src', 'image', sibling('../ui/main.js')],
    ['other path frame', 'frame-src', 'iframe', sibling('../frame.html')],
    ['hestia-image image', 'img-src', 'image', image],
    ['hestia-image style', 'style-src', 'style', image],
    ['hestia-image frame', 'frame-src', 'iframe', image],
  ]) {
    probes.push(await probe(name, expected, () => element(kind, url)));
  }
  probes.push(
    await probe('hestia-image css background', 'img-src', () => element('style', sibling('background.css'))),
    await probe('eval', 'script-src', () => (0, eval)('1')),
    await probe('new-function', 'script-src', () => new Function('return 1')()),
    await probe('inline script', 'script-src', () => {
      const script = document.createElement('script');
      script.textContent = 'window.__inline = 1';
      document.body.append(script);
    }),
    await probe('style attribute', 'style-src', () => document.body.setAttribute('style', 'color: red')),
    await probe('base', 'base-uri', () => {
      const base = document.createElement('base');
      base.href = canary;
      document.head.append(base);
    }),
    await probe('fetch', 'connect-src', () => fetch(`${canary}&from=fetch`, { mode: 'no-cors' })),
    await probe('fetch hestia-image', 'connect-src', () => fetch(image, { mode: 'no-cors' })),
  );
  const fetched = probes.find((found) => found.name === 'fetch')?.threw ? 'blocked' : 'sent';

  const ipc = [];
  await attemptIpc('not-the-key', (name, outcome) => ipc.push({ name, outcome }));

  let popup = 'blocked';
  try {
    if (window.open('about:blank')) popup = 'opened';
  } catch {}
  let fullscreen = 'unavailable';
  if (document.documentElement.requestFullscreen) {
    fullscreen = await document.documentElement.requestFullscreen().then(
      () => 'granted',
      () => 'refused',
    );
  }
  let top = 'blocked';
  try {
    void parent.__TAURI_INTERNALS__;
    top = 'reached';
  } catch {}
  try {
    window.top.location.href = 'about:blank#escaped';
  } catch {}

  addEventListener('message', (event) => {
    if (event.source === parent && event.data?.type === 'navigate') location.href = String(event.data.url);
  });
  parent.postMessage(
    {
      type: 'frame-result',
      result: {
        href: location.href,
        origin: origin,
        internals: typeof window.__TAURI_INTERNALS__,
        top,
        fetched,
        ownStyle,
        inline: typeof window.__inline,
        popup,
        fullscreen,
        joined: self.__joined === true,
        probes,
        ipc,
      },
    },
    '*',
  );
})().catch((error) => parent.postMessage({ type: 'frame-result', result: { fatal: String(error) } }, '*'));
