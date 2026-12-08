(async () => {
  const canary = self.__canary;
  const violations = [];
  let wake = () => {};
  document.addEventListener('securitypolicyviolation', (event) => {
    violations.push({ directive: event.effectiveDirective, blocked: event.blockedURI });
    wake();
  });
  const settle = () => new Promise((resolve) => setTimeout(resolve, 0));
  const sibling = (path) => new URL(path, location.href).href;

  const ownStyle = getComputedStyle(document.body).color === 'rgb(1, 2, 3)';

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

  const load = (name, kind, url) =>
    probe(
      name,
      () =>
        new Promise((resolve) => {
          const element = kind === 'image' ? new Image() : document.createElement(kind === 'style' ? 'link' : kind);
          if (kind === 'style') element.rel = 'stylesheet';
          element[kind === 'style' ? 'href' : 'src'] = url;
          element.addEventListener('load', resolve);
          element.addEventListener('error', resolve);
          wake = resolve;
          if (kind !== 'image') document.body.append(element);
          setTimeout(resolve, 3000);
        }),
    );

  const probes = [];
  for (const [name, kind, url] of [
    ['remote script', 'script', `${canary}&from=script`],
    ['remote style', 'style', `${canary}&from=style`],
    ['remote image', 'image', `${canary}&from=image`],
    ['remote frame', 'iframe', `${canary}&from=frame`],
    ['other path script', 'script', sibling('../ui/main.js')],
    ['other path style', 'style', sibling('../ui/main.js')],
    ['other path image', 'image', sibling('../ui/main.js')],
    ['other path frame', 'iframe', sibling('../frame.html')],
  ]) {
    probes.push(await load(name, kind, url));
  }
  probes.push(
    await probe('eval', () => (0, eval)('1')),
    await probe('new-function', () => new Function('return 1')()),
    await probe('inline script', () => {
      const script = document.createElement('script');
      script.textContent = 'window.__inline = 1';
      document.body.append(script);
    }),
    await probe('style attribute', () => document.body.setAttribute('style', 'color: red')),
    await probe('base', () => {
      const base = document.createElement('base');
      base.href = canary;
      document.head.append(base);
    }),
  );

  let fetched = 'sent';
  try {
    await fetch(`${canary}&from=fetch`, { mode: 'no-cors' });
  } catch {
    fetched = 'blocked';
  }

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
        probes,
        ipc,
        violations,
      },
    },
    '*',
  );
})().catch((error) => parent.postMessage({ type: 'frame-result', result: { fatal: String(error) } }, '*'));
