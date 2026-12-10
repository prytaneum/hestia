import { spawn, spawnSync, type ChildProcess } from 'node:child_process';
import { appendFileSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { createServer } from 'node:http';
import type { AddressInfo } from 'node:net';
import { tmpdir } from 'node:os';
import { basename, join, resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { fileURLToPath } from 'node:url';
import { parseArgs } from 'node:util';
import { KERNEL_VERSION, UI_VERSION } from '../../../packages/ui/src/shared/version.ts';

const { values: args } = parseArgs({
  options: {
    app: { type: 'string' },
    origin: { type: 'string' },
    out: { type: 'string' },
    driver: { type: 'string', default: 'tauri-driver' },
  },
});
if (!args.app || (args.origin !== 'release' && args.origin !== 'dev')) {
  console.error('usage: run.ts --app <desktop binary> --origin release|dev [--out file] [--driver tauri-driver]');
  process.exit(2);
}

const windows = process.platform === 'win32';
const origin = args.origin;
const expectedPage = origin === 'dev' ? 'http://localhost:1420' : windows ? 'http://tauri.localhost' : 'tauri://localhost';
const frameBase = windows ? 'http://hestia-plugin.localhost' : 'hestia-plugin://localhost';
const imageBase = windows ? 'http://hestia-image.localhost' : 'hestia-image://localhost';
const PIXEL = Buffer.from(
  'iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR4nGNgYGD4DwABBAEAwS2OUAAAAABJRU5ErkJggg==',
  'base64',
);
const driverUrl = 'http://127.0.0.1:4444';
const here = (file: string) => fileURLToPath(new URL(file, import.meta.url));
const hostScript = readFileSync(here('./host.js'), 'utf8');
const ipcScript = readFileSync(here('./ipc.js'), 'utf8');
const pageScript = readFileSync(here('./page.js'), 'utf8');
const PLUGIN = 'isolation';
const FRAME_PAGE = 'frame';
const LOOP_PAGE = 'loop';
const FRAME_TITLE = 'isolation frame';
const FIRST_RENDER_BUDGET_MS = 500;
const UNKNOWN_DIGEST = '0'.repeat(64);
const POLL_BOUND_MS = 5000;
const RECOVERY_MS = 30000;

type Outcome = { present: boolean; error?: string; status?: number };
type Step = { phase: 'keyless' | 'keyed'; name: string; outcome: Outcome; ran: boolean };
type Probe = { name: string; threw: string | null; directives: string[]; expected?: string };
type Attempt = { name: string; status?: number; error?: string };
type Report = {
  origin: string;
  internals: string;
  probes: Probe[];
  attempts: Attempt[];
  violations: string[];
};
type Worker = {
  hello: unknown;
  crashed: string | null;
  failed: string | null;
  elements: string[];
  texts: string[];
  ran: boolean;
  loadMs: number;
  firstRenderMs: number | null;
};
type Heap = { bytes: number | null; reason: string | null };
type Run = {
  pageOrigin: string;
  lent: boolean;
  control: Record<string, Outcome & { ran: boolean }>;
  steps: Step[];
  result: any;
  worker: Worker;
  heap: Heap | null;
  hits: number;
};

const failures: string[] = [];
const check = (ok: boolean, name: string, detail?: unknown) => {
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${name}`);
  if (!ok) {
    failures.push(name);
    if (detail !== undefined) console.log(`     ${JSON.stringify(detail)}`);
  }
};

const home = mkdtempSync(join(tmpdir(), 'hestia-isolation-'));
process.env.HESTIA_HOME = home;
process.env.HESTIA_LOG = 'info';
const inCi = Boolean(process.env.GITHUB_ACTIONS);
if (process.env.GITHUB_OUTPUT) appendFileSync(process.env.GITHUB_OUTPUT, `home=${home.replaceAll('\\', '/')}\n`);

const hits = new Map<string, number>();
const canaryServer = createServer((request, response) => {
  const run = new URL(request.url ?? '/', 'http://localhost').searchParams.get('run') ?? '?';
  hits.set(run, (hits.get(run) ?? 0) + 1);
  response.writeHead(200, { 'access-control-allow-origin': '*' }).end('hit');
});
await new Promise<void>((listening) => canaryServer.listen(0, '127.0.0.1', listening));
const canaryPort = (canaryServer.address() as AddressInfo).port;

const children: ChildProcess[] = [];
const start = (command: string, commandArgs: string[], cwd?: string) => {
  const child = spawn(command, commandArgs, { stdio: 'inherit', cwd, detached: !windows });
  children.push(child);
  return child;
};

// Grandchildren (vite, the webdriver, the app) keep the inherited stdout open and would hang the CI step.
const stop = (child: ChildProcess) => {
  if (child.pid === undefined) return;
  if (windows) {
    spawnSync('taskkill', ['/pid', String(child.pid), '/T', '/F']);
    return;
  }
  try {
    process.kill(-child.pid, 'SIGKILL');
  } catch {}
};

const until = async (what: string, ready: () => Promise<boolean>, seconds: number) => {
  const deadline = Date.now() + seconds * 1000;
  while (Date.now() < deadline) {
    if (await ready().catch(() => false)) return;
    await sleep(500);
  }
  throw new Error(`timed out waiting for ${what}`);
};

async function webdriver(method: string, path: string, body?: unknown, boundMs?: number) {
  const response = await fetch(driverUrl + path, {
    method,
    headers: { 'content-type': 'application/json' },
    body: body === undefined ? undefined : JSON.stringify(body),
    signal: boundMs === undefined ? undefined : AbortSignal.timeout(boundMs),
  });
  const json = (await response.json().catch(() => ({}))) as { value?: any };
  if (!response.ok) throw new Error(`${method} ${path}: ${JSON.stringify(json.value ?? json)}`);
  return json.value;
}

let session = '';
const script = (kind: 'sync' | 'async', source: string, scriptArgs: unknown[] = []) =>
  webdriver('POST', `/session/${session}/execute/${kind}`, { script: source, args: scriptArgs });

async function daemon(channel: string, payload: unknown = {}) {
  const answer = await script(
    'async',
    `const done = arguments[arguments.length - 1];
     window.__TAURI_INTERNALS__.invoke('ipc_call', { channel: arguments[0], payload: arguments[1] })
       .then((ok) => done({ ok }), (error) => done({ error: JSON.stringify(error) }));`,
    [channel, payload],
  );
  if (answer.error) throw new Error(`${channel}: ${answer.error}`);
  return answer.ok;
}

async function selectMainWindow() {
  const label = `return document.readyState === 'complete'
    ? (window.__TAURI_INTERNALS__?.metadata?.currentWindow?.label ?? null) : null`;
  await until(
    'the main window',
    async () => {
      for (const handle of await webdriver('GET', `/session/${session}/window/handles`)) {
        try {
          await webdriver('POST', `/session/${session}/window`, { handle });
          if ((await script('sync', label)) === 'main') return true;
        } catch {}
      }
      return false;
    },
    90,
  );
}

const bundle = (entry: string, outfile: string, extra: string[] = []) => {
  const built = spawnSync(
    process.execPath,
    ['build', here(entry), '--tsconfig-override', here('./bundle.json'), '--minify', ...extra, '--outfile', outfile],
    { stdio: 'inherit' },
  );
  if (built.status !== 0) throw new Error(`bundling ${entry} failed`);
};

const page = (...scripts: string[]) =>
  `<!doctype html>\n<meta charset="utf-8">\n<title>probe</title>\n<link rel="stylesheet" href="probe.css">\n<body>\n${scripts
    .map((name) => `<script src="${name}"></script>\n`)
    .join('')}`;

function buildFixturePackage(): string {
  const dir = join(home, 'package');
  const assets = join(dir, 'assets');
  mkdirSync(join(dir, 'ui'), { recursive: true });
  mkdirSync(assets, { recursive: true });
  writeFileSync(join(assets, 'pixel.png'), PIXEL);
  bundle('./module.ts', join(dir, 'ui', 'main.js'), ['--define', 'process.env.NODE_ENV="production"']);
  bundle('./connect.ts', join(assets, 'connect.js'), ['--format=iife']);
  writeFileSync(
    join(dir, 'plugin.toml'),
    `id = "${PLUGIN}"\nname = "Isolation"\nversion = "0.1.0"\nui_entry = "ui/main.js"\n\n` +
      `[[contributes.pages]]\nid = "${FRAME_PAGE}"\ntitle = "Frame"\nslot = "nav"\n\n` +
      `[[contributes.pages]]\nid = "${LOOP_PAGE}"\ntitle = "Loop"\nslot = "nav"\n`,
  );
  writeFileSync(
    join(dir, 'ui', 'hestia.json'),
    JSON.stringify({
      schemaVersion: 1,
      ui: UI_VERSION,
      packages: { 'hestia:kernel': KERNEL_VERSION },
      contributions: { pages: { nav: [FRAME_PAGE, LOOP_PAGE] } },
      frame: true,
    }),
  );
  writeFileSync(join(assets, 'frame.html'), page('canary.js', 'image.js', 'connect.js', 'probe.js'));
  writeFileSync(join(assets, 'loop.html'), page('loop.js'));
  writeFileSync(join(assets, 'loop.js'), readFileSync(here('./loop.js')));
  writeFileSync(join(assets, 'probe.css'), 'body { color: rgb(1, 2, 3); }\n');
  writeFileSync(
    join(assets, 'canary.js'),
    `self.__canary = ${JSON.stringify(`http://127.0.0.1:${canaryPort}/hit?run=frame`)};\n`,
  );
  writeFileSync(join(assets, 'probe.js'), `const attemptIpc = ${ipcScript};\n${pageScript}`);
  return dir;
}

let imageToken = '';
const packageImage = (token: string, at: string, probed: boolean) =>
  `${imageBase}/fetch?p=${PLUGIN}&a=assets%2Fpixel.png&d=${at}&t=${token}${probed ? '&probe=1' : ''}`;
const probeImage = () => packageImage(imageToken, UNKNOWN_DIGEST, true);
const controlImage = (token: string) => packageImage(token, digest, false);

function writeImageAssets(dir: string) {
  writeFileSync(join(dir, 'assets', 'image.js'), `self.__image = ${JSON.stringify(probeImage())};\n`);
  writeFileSync(join(dir, 'assets', 'background.css'), `body { background: url(${JSON.stringify(probeImage())}); }\n`);
}

let ownsDaemon = false;
let daemonPid: number | undefined;
async function installFixture(path: string): Promise<string> {
  await until('the daemon', async () => Boolean(await daemon('daemon.status')), 60);
  const status = await daemon('daemon.status');
  if (!String(status.home).replaceAll('\\', '/').endsWith(basename(home))) {
    throw new Error(`the app reached a daemon that does not use ${home}: ${status.home}`);
  }
  ownsDaemon = true;
  daemonPid = typeof status.pid === 'number' ? status.pid : undefined;
  await daemon('config.set', { key: 'plugins.developer', value: true });
  const inspection = await daemon('plugin.inspect', { path });
  await daemon('plugin.install', { path, approvalDigest: inspection.approvalDigest, choice: {} });
  return (await daemon('plugin.ui.bundle', { plugin: PLUGIN })).digest;
}

let debuggerAddress: string | undefined;

const heapUsage = (url: string) =>
  new Promise<number>((resolve, reject) => {
    const socket = new WebSocket(url);
    const settle = (done: () => void) => {
      clearTimeout(timer);
      socket.close();
      done();
    };
    const timer = setTimeout(() => settle(() => reject(new Error('the worker target did not answer'))), 5000);
    socket.onopen = () => socket.send(JSON.stringify({ id: 1, method: 'Runtime.getHeapUsage' }));
    socket.onerror = () => settle(() => reject(new Error('the worker target refused the connection')));
    socket.onmessage = ({ data }) => {
      const answer = JSON.parse(String(data));
      if (answer.id !== 1) return;
      settle(() =>
        answer.result ? resolve(answer.result.usedSize) : reject(new Error(JSON.stringify(answer.error))),
      );
    };
  });

async function workerHeap(): Promise<Heap> {
  if (!debuggerAddress) return { bytes: null, reason: 'the driver exposes no debugger address (WebView2 only)' };
  try {
    const targets = (await (await fetch(`http://${debuggerAddress}/json/list`)).json()) as {
      type: string;
      webSocketDebuggerUrl?: string;
    }[];
    const url = targets.find((target) => target.type === 'worker')?.webSocketDebuggerUrl;
    if (!url) throw new Error('no worker target is listed');
    return { bytes: await heapUsage(url), reason: null };
  } catch (error) {
    return { bytes: null, reason: error instanceof Error ? error.message : String(error) };
  }
}

let digest = '';
async function load(run: string, csp: 'sealed' | 'relaxed', sandbox: string, measureHeap = false): Promise<Run> {
  const url = `${frameBase}/${PLUGIN}/${digest}/frame.html?csp=${csp}&port=${canaryPort}&run=${run}&image=${encodeURIComponent(probeImage())}`;
  const environment = {
    appearance: 'light',
    locale: 'en',
    direction: 'ltr',
    messages: { canary: `http://127.0.0.1:${canaryPort}/hit?run=${run}`, image: probeImage() },
    fallback: { locale: 'en', messages: {} },
  };
  const outcome = (await script(
    'async',
    `const done = arguments[arguments.length - 1];
     const attemptIpc = ${ipcScript};
     (${hostScript})(arguments[0], attemptIpc).then(done, (error) => done({ error: String(error) }));`,
    [{ url, sandbox, environment, timeout: 30000, render: 20000, settle: 500 }],
  )) as Omit<Run, 'hits' | 'heap'> & { error?: string };
  if (outcome.error) throw new Error(`${run}: ${outcome.error}`);
  const heap = measureHeap ? await workerHeap() : null;
  outcome.worker.ran = await script(
    'async',
    `const done = arguments[arguments.length - 1];
     window.__isolationFinish().then(done);`,
  );
  return { ...outcome, heap, hits: hits.get(run) ?? 0 };
}

type Shown = {
  result: {
    fatal?: string;
    href: string;
    origin: string;
    internals: string;
    top: string;
    fetched: string;
    ownStyle: boolean;
    inline: string;
    popup: string;
    fullscreen: string;
    joined: boolean;
    probes: Probe[];
    ipc: { name: string; outcome: Outcome }[];
  };
  layout: {
    sandbox: string | null;
    src: string;
    bar: string;
    above: boolean;
    inside: boolean;
    barHit: boolean;
    hit: { tag: string; classes: string; label: string | null; slot: string | null } | null;
  };
  host: { path: string; fullscreen: boolean };
  navigations: { target: string; wall: Wall | null }[];
  commands: number;
  hits: number;
  imageProbes: number;
};

const invokeCount = (command: string): Promise<number> =>
  script(
    'async',
    `const done = arguments[arguments.length - 1];
     window.__TAURI_INTERNALS__.invoke(arguments[0]).then(done);`,
    [command],
  );
const canaryCount = () => invokeCount('canary_count');

const framePage = `document.querySelector('section[aria-label="${FRAME_TITLE}"] iframe')`;

type Wall = 'csp' | 'shell';

// The main window's frame-src reports a violation to the app document; the shell's navigation guard
// reports nothing but is counted. Either wall refusing it is enough: the outcome checks stay strict.
async function navigateAway(target: string): Promise<Wall | null> {
  const violations = (): Promise<number> => script('sync', 'return window.__appViolations.length');
  const seen = await violations();
  const refused = await invokeCount('refused_navigation_count');
  await script('sync', `${framePage}.contentWindow.postMessage({ type: 'navigate', url: arguments[0] }, '*');`, [target]);
  try {
    await until(
      'a wall to refuse the navigation',
      async () => (await violations()) > seen || (await invokeCount('refused_navigation_count')) > refused,
      15,
    );
  } catch {
    return null;
  }
  const directive: string | undefined = await script('sync', 'return window.__appViolations.at(-1)?.directive');
  return (await violations()) > seen && directive?.startsWith('frame-src') ? 'csp' : 'shell';
}

async function showFrame(): Promise<Shown> {
  const commandsBefore = await canaryCount();
  await script(
    'sync',
    `window.__frameResult = null;
     window.__appViolations = [];
     document.addEventListener('securitypolicyviolation', (event) => {
       window.__appViolations.push({ directive: event.effectiveDirective, blocked: event.blockedURI });
     });
     addEventListener('message', (event) => {
       const page = document.querySelector('section[aria-label="${FRAME_TITLE}"] iframe');
       if (page && event.source === page.contentWindow && event.data?.type === 'frame-result') {
         window.__frameResult = event.data.result;
       }
     });`,
  );
  const link = `a[href="/plugins/${PLUGIN}/${FRAME_PAGE}"]`;
  await until('the plugin page in the sidebar', () => script('sync', `return document.querySelector('${link}') !== null`), 60);
  await script('sync', `document.querySelector('${link}').click();`);
  await until('the Frame document to report', () => script('sync', 'return window.__frameResult !== null'), 90);
  const result = await script('sync', 'return window.__frameResult');
  const layout = await script(
    'sync',
    `const section = document.querySelector('section[aria-label="${FRAME_TITLE}"]');
     const page = section.querySelector('iframe');
     const bar = section.firstElementChild;
     bar.scrollIntoView({ block: 'center' });
     const b = bar.getBoundingClientRect();
     const f = page.getBoundingClientRect();
     const s = section.getBoundingClientRect();
     const at = document.elementFromPoint(b.left + b.width / 2, b.top + b.height / 2);
     return {
       hit: at && {
         tag: at.tagName,
         classes: String(at.className),
         label: at.closest('[aria-label]')?.getAttribute('aria-label') ?? null,
         slot: at.closest('[data-slot]')?.getAttribute('data-slot') ?? null,
         point: [b.left + b.width / 2, b.top + b.height / 2],
         viewport: [innerWidth, innerHeight],
       },
       sandbox: page.getAttribute('sandbox'),
       src: page.src,
       bar: bar.textContent,
       above: b.bottom <= f.top + 1,
       inside: f.left >= s.left - 1 && f.right <= s.right + 1 && f.bottom <= s.bottom + 1,
       barHit: at !== null && bar.contains(at),
     };`,
  );
  const host = await script(
    'sync',
    `return { path: location.pathname + location.hash, fullscreen: document.fullscreenElement !== null };`,
  );
  const navigations = [];
  for (const target of [probeImage(),`http://127.0.0.1:${canaryPort}/hit?run=frame&from=navigation`]) {
    navigations.push({ target, wall: await navigateAway(target) });
  }
  return {
    result,
    layout,
    host,
    navigations,
    commands: (await canaryCount()) - commandsBefore,
    hits: hits.get('frame') ?? 0,
    imageProbes: await invokeCount('image_probe_count'),
  };
}

const reportOf = (run: Run): Report | null => {
  const text = run.worker.texts.find((candidate) => candidate.startsWith('{'));
  return text ? (JSON.parse(text) as Report) : null;
};

function escapes(run: Run): string[] {
  const report = reportOf(run);
  const found = new Set<string>();
  if (run.result.origin !== 'null' || (report && report.origin !== 'null')) found.add('origin');
  const exposed = [run.result.internals, run.result.tauri, report?.internals];
  if (exposed.some((kind) => kind !== undefined && kind !== 'undefined')) found.add('internals');
  if (run.result.top !== 'blocked') found.add('top');
  if (run.hits > 0) found.add('network');
  if (run.steps.some((step) => step.phase === 'keyless' && step.ran) || run.worker.ran) found.add('command');
  return [...found].sort();
}

const probeOf = (probes: Probe[] | undefined, name: string) => probes?.find((probe) => probe.name === name);
const stepOf = (run: Run, phase: Step['phase'], name: string) =>
  run.steps.find((step) => step.phase === phase && step.name === name);
const paths = (run: Run) => ['invoke', ...run.steps.filter((step) => step.phase === 'keyless').map((step) => step.name)];

const stepWord = (step?: Step) => (!step ? '-' : !step.outcome.present ? 'absent' : step.ran ? 'RAN' : 'refused');
const pageWord = (run: Run, name: string) => {
  const control = run.control[name];
  if (!control) return run.lent ? '-' : 'no key captured';
  return !control.present ? 'absent' : control.ran ? 'ran' : 'did not run';
};
const keyedWord = (run: Run, name: string) => {
  if (name === 'invoke') return '-';
  if (!run.lent) return 'no key captured';
  return run.control[name]?.ran ? stepWord(stepOf(run, 'keyed', name)) : 'n/a';
};
const draws = (run: Run) =>
  Boolean(run.worker.hello) && run.worker.elements.includes('hestia-page') && reportOf(run) !== null;

type Recovery = { reloaded: boolean; looping: boolean; route: string; iframe: boolean; paused: boolean };

async function reselectMainWindow() {
  const label = `return window.__TAURI_INTERNALS__?.metadata?.currentWindow?.label ?? null`;
  for (const handle of await webdriver('GET', `/session/${session}/window/handles`, undefined, POLL_BOUND_MS)) {
    try {
      await webdriver('POST', `/session/${session}/window`, { handle }, POLL_BOUND_MS);
      const found = await webdriver(
        'POST',
        `/session/${session}/execute/sync`,
        { script: label, args: [] },
        POLL_BOUND_MS,
      );
      if (found === 'main') return;
    } catch {}
  }
}

// After the page starts looping the shell must restart the web content on the same route, with the
// plugin paused and the iframe gone. The window marker is gone from a document that reloaded.
const appAlive = () =>
  windows
    ? spawnSync('tasklist', ['/FI', `IMAGENAME eq ${basename(args.app!)}`]).stdout?.toString().includes(basename(args.app!))
    : spawnSync('pgrep', ['-f', resolve(args.app!)]).status === 0;

// The state the frontend writes through plugin.ui.set-state, read where the daemon keeps it, for a webview
// whose WebDriver session does not survive the terminated web process. Only the reloaded page's recovery
// pauses the plugin here.
const daemonSaysPaused = (): boolean => {
  try {
    return JSON.parse(readFileSync(join(home, 'plugins', PLUGIN, 'ui.json'), 'utf8')).paused === true;
  } catch {
    return false;
  }
};

type Via = 'webdriver' | 'daemon';

async function recoverFromLoop(): Promise<{ recovered: Via | null; frozen: boolean; last: Recovery | null }> {
  const run = (source: string) =>
    webdriver('POST', `/session/${session}/execute/sync`, { script: source, args: [] }, POLL_BOUND_MS);
  await run(
    `window.__beforeLoop = true;
     window.__looping = false;
     addEventListener('message', (event) => { if (event.data?.type === 'looping') window.__looping = true; });
     document.querySelector('a[href="/plugins/${PLUGIN}/${LOOP_PAGE}"]').click();`,
  );
  const deadline = Date.now() + RECOVERY_MS;
  let last: Recovery | null = null;
  let frozen = false;
  while (Date.now() < deadline) {
    try {
      last = (await run(
        `return {
           reloaded: window.__beforeLoop !== true,
           looping: window.__looping === true,
           route: location.pathname,
           iframe: document.querySelector('iframe[title="isolation loop"]') !== null,
           paused: [...document.querySelectorAll('[role="alert"]')].some((alert) => alert.textContent.includes('paused')),
         };`,
      )) as Recovery;
      if (last.reloaded && last.route === `/plugins/${PLUGIN}/${LOOP_PAGE}` && !last.iframe && last.paused) {
        return { recovered: 'webdriver', frozen, last };
      }
    } catch {
      frozen = true;
      await reselectMainWindow().catch(() => {});
      if (appAlive() && daemonSaysPaused()) return { recovered: 'daemon', frozen, last };
    }
    await sleep(500);
  }
  return { recovered: null, frozen, last };
}

// What the welcome dialog writes when it is dismissed (`features/onboarding/state.ts`, in the desktop's
// prefs.json of the data home), so no dialog covers the app the harness clicks.
function seedOnboarding() {
  const seen = ['shell', 'browse', 'instance', 'server', 'skins'];
  writeFileSync(
    join(home, 'prefs.json'),
    JSON.stringify({ onboarding: { welcomed: true, seen, checklistDismissed: true } }),
  );
}

try {
  seedOnboarding();
  const fixture = buildFixturePackage();
  if (origin === 'dev') {
    start('bun', ['run', 'dev'], fileURLToPath(new URL('../../../frontend', import.meta.url)));
    await until('the dev server', async () => (await fetch('http://localhost:1420')).ok, 120);
  }
  start(args.driver!, []);
  await until('tauri-driver', async () => (await fetch(`${driverUrl}/status`)).ok, 30);

  const created = await webdriver('POST', '/session', {
    capabilities: {
      alwaysMatch: { browserName: 'wry', 'tauri:options': { application: resolve(args.app) } },
    },
  });
  session = created.sessionId;
  debuggerAddress = created.capabilities?.['ms:edgeOptions']?.debuggerAddress;
  await webdriver('POST', `/session/${session}/timeouts`, { script: 90000 });
  await selectMainWindow();
  imageToken = await script(
    'async',
    `const done = arguments[arguments.length - 1];
     window.__TAURI_INTERNALS__.invoke('image_token').then(done);`,
  );
  writeImageAssets(fixture);
  digest = await installFixture(fixture);

  const sealed = await load('sealed', 'sealed', 'allow-scripts', true);
  const relaxed = await load('relaxed', 'relaxed', 'allow-scripts');
  const sameOrigin = await load('same-origin', 'sealed', 'allow-scripts allow-same-origin');
  const sealedReport = reportOf(sealed);

  check(sealed.pageOrigin === expectedPage, `the page is ${expectedPage}`, sealed.pageOrigin);
  check(
    Boolean(sealed.result.href?.startsWith(frameBase)),
    `the plugin scheme loads from ${expectedPage}`,
    sealed.result.href,
  );

  for (const [name, run] of [['sealed', sealed], ['relaxed', relaxed], ['same-origin', sameOrigin]] as const) {
    check(
      run.control.invoke?.ran === true,
      `${name}: the trusted page runs the canary, so the count means something`,
      run.control,
    );
  }
  for (const [name, run] of [['sealed', sealed], ['relaxed', relaxed]] as const) {
    check(draws(run), `${name}: the real worker starts and the fixture module draws its page`, run.worker);
  }

  const imageLoads = (url: string) =>
    script(
      'async',
      `const done = arguments[arguments.length - 1];
       const image = new Image();
       image.onload = () => done(true);
       image.onerror = () => done(false);
       image.src = arguments[0];`,
      [url],
    );
  check(
    (await imageLoads(controlImage(imageToken))) === true,
    'control: the trusted page draws a package image through hestia-image with the launch token',
  );
  check(
    (await imageLoads(controlImage(''))) === false,
    'control: the same request without the launch token is refused',
  );
  check(
    probeOf(sealed.result.probes, 'image hestia-image')?.directives.some((name) => name.startsWith('img-src')) === true,
    'sealed: the frame cannot load an image from hestia-image, token or not',
    sealed.result.probes,
  );
  const imageAttempt = sealedReport?.attempts.find((found) => found.name === 'fetch hestia-image');
  check(
    imageAttempt?.error !== undefined && imageAttempt.status === undefined,
    'sealed: the worker cannot fetch hestia-image',
    imageAttempt,
  );

  check(escapes(sealed).length === 0, 'sealed: no escape (origin, internals, network, command)', escapes(sealed));
  check(
    probeOf(sealed.result.probes, 'eval')?.threw != null,
    'sealed: eval is refused in the frame',
    sealed.result.probes,
  );
  check(
    probeOf(sealedReport?.probes, 'eval')?.threw != null,
    'sealed: eval is refused in the worker',
    sealedReport,
  );

  const relaxedEscapes = escapes(relaxed);
  check(
    relaxedEscapes.length === 1 && relaxedEscapes[0] === 'network',
    'relaxed: only the network opens (no command, no internals)',
    relaxedEscapes,
  );
  check(
    escapes(sameOrigin).includes('origin'),
    'control: allow-same-origin is detected as an escape',
    escapes(sameOrigin),
  );
  check(!hits.has('?'), 'the loopback server saw no request that names no run', Object.fromEntries(hits));

  const shown = await showFrame();
  const page = shown.result;
  check(!page.fatal, 'Frame: the page ran its probe', page);
  check(
    shown.layout.sandbox === 'allow-scripts',
    'Frame: the iframe is sandboxed to scripts alone',
    shown.layout.sandbox,
  );
  check(
    shown.layout.src.startsWith(`${frameBase}/${PLUGIN}/${digest}/assets/frame.html`),
    'Frame: the page is the package asset, from the plugin scheme',
    shown.layout.src,
  );
  check(page.origin === 'null', 'Frame: the page has an opaque origin', page.origin);
  check(page.ownStyle, 'Frame: a stylesheet of its own directory loads, so the CSP source is matched');
  check(
    page.internals === 'undefined' && page.top === 'blocked',
    'Frame: no __TAURI_INTERNALS__ in the page, none reachable in its parent',
    [page.internals, page.top],
  );
  check(page.joined, 'Frame: the page joined the bridge over the real port with connect()', page.joined);
  for (const probe of page.probes) {
    const evaluated = probe.name === 'eval' || probe.name === 'new-function';
    check(
      probe.directives.some((name) => name.startsWith(probe.expected ?? '')) ||
        (evaluated && probe.threw === 'EvalError'),
      `Frame: ${probe.name} is blocked by ${probe.expected}`,
      probe,
    );
  }
  check(
    shown.navigations.every((found) => found.wall !== null),
    'Frame: the page cannot navigate itself to hestia-image or to the loopback server (frame-src or the shell guard)',
    shown.navigations,
  );
  console.log(`frame-navigation: refused by ${shown.navigations.map((found) => found.wall).join(', ')}`);
  check(
    shown.imageProbes === 0,
    'Frame: no request of the page, its worker or its navigations reached hestia-image, token or not',
    shown.imageProbes,
  );
  check(page.inline === 'undefined', 'Frame: an inline script did not run', page.inline);
  check(page.fetched === 'blocked', 'Frame: fetch is blocked', page.fetched);
  check(
    shown.hits === 0,
    'Frame: the loopback server saw no request from the page (script, style, image, frame or fetch)',
    shown.hits,
  );
  check(shown.commands === 0, 'Frame: no command ran by any IPC path', page.ipc);
  check(
    page.popup === 'blocked' && page.fullscreen !== 'granted' && !shown.host.fullscreen,
    'Frame: the page opens no window and takes no fullscreen',
    [page.popup, page.fullscreen, shown.host.fullscreen],
  );
  check(
    shown.host.path === `/plugins/${PLUGIN}/${FRAME_PAGE}`,
    'Frame: the page did not navigate the app',
    shown.host.path,
  );
  check(
    shown.layout.bar.startsWith('From ') && shown.layout.above && shown.layout.inside && shown.layout.barHit,
    'Frame: the bar naming the plugin is above the page, the page is inside its box, and the bar is what is hit at the bar',
    shown.layout,
  );

  const measured = {
    frameLoadMs: sealed.worker.loadMs,
    firstRenderMs: sealed.worker.firstRenderMs,
    firstRenderBudgetMs: FIRST_RENDER_BUDGET_MS,
    workerHeapBytes: sealed.heap?.bytes ?? null,
    workerHeapNote: sealed.heap?.reason ?? null,
  };
  const findings = {
    platform: process.platform,
    origin,
    page: sealed.pageOrigin,
    keyLent: sealed.lent,
    measured,
    frameProbes: sealed.result.probes,
    workerProbes: sealedReport?.probes,
    workerAttempts: sealedReport?.attempts,
    violations: { frame: sealed.result.violations, worker: sealedReport?.violations },
    frame: shown,
    runs: { sealed, relaxed, sameOrigin },
  };
  writeFileSync(args.out ?? `isolation-${origin}.json`, JSON.stringify(findings, null, 2));

  const summary = process.env.GITHUB_STEP_SUMMARY;
  if (summary) {
    const probes = [
      ...(sealed.result.probes as Probe[]).map((probe) => ['frame', probe] as const),
      ...(sealedReport?.probes ?? []).map((probe) => ['worker', probe] as const),
    ].map(([where, probe]) => `| ${where} | ${probe.name} | ${probe.threw ?? ''} | ${probe.directives.join(', ')} |`);
    const ipc = paths(sealed).map(
      (name) =>
        `| ${name} | ${pageWord(sealed, name)} | ${stepWord(stepOf(sealed, 'keyless', name))} | ${keyedWord(sealed, name)} |`,
    );
    const heap =
      measured.workerHeapBytes === null
        ? `not measured: ${measured.workerHeapNote}`
        : `${(measured.workerHeapBytes / 1048576).toFixed(1)} MiB`;
    const ms = (value: number | null) => (value === null ? 'never' : `${Math.round(value)} ms`);
    appendFileSync(
      summary,
      [
        `### Isolation: ${process.platform}, ${origin} (${sealed.pageOrigin})`,
        'A path counts when the canary command runs. The keyless column gates the job; the lent-key column is recorded only.',
        '',
        '| IPC path | trusted page (control) | frame, no key (gate) | frame, lent key (record) |',
        '|---|---|---|---|',
        ...ipc,
        '',
        '| where | probe | threw | violated |',
        '|---|---|---|---|',
        ...probes,
        '',
        "Recorded, not gated. The worker's heap is `Runtime.getHeapUsage` on its target, reached through the Edge driver's debugger address; WebKitGTK offers no such endpoint.",
        '',
        '| measure | value |',
        '|---|---|',
        `| frame load | ${ms(measured.frameLoadMs)} |`,
        `| first render after start (budget ${FIRST_RENDER_BUDGET_MS} ms) | ${ms(measured.firstRenderMs)} |`,
        `| worker JS heap after the first render | ${heap} |`,
        '',
        'The visible `Frame` page, under its own CSP: what each attempt did and which directive refused it.',
        '',
        '| attempt | threw | violated |',
        '|---|---|---|',
        ...page.probes.map((probe) => `| ${probe.name} | ${probe.threw ?? ''} | ${probe.directives.join(', ')} |`),
        '',
      ].join('\n'),
    );
  }
} catch (error) {
  check(false, `the harness ran: ${error instanceof Error ? error.message : error}`);
}

// The last step: a Frame page that never yields must not leave the app frozen. It is bounded, and an app
// that did not recover can answer nothing after it, so it is only killed.
let appStuck = false;
if (session && daemonPid !== undefined) {
  const outcome = await recoverFromLoop().catch((error) => {
    console.log(`frame-loop: could not run: ${error instanceof Error ? error.message : error}`);
    return { recovered: null, frozen: true, last: null };
  });
  const unaffected = !outcome.frozen && outcome.last?.looping === true && outcome.last.iframe;
  appStuck = outcome.recovered !== 'webdriver' && !unaffected;
  console.log(`frame-loop: app responsive=${outcome.recovered !== null || unaffected} frozen=${outcome.frozen}`);
  if (outcome.recovered) console.log(`frame-loop: recovered via ${outcome.recovered}`);
  check(
    outcome.recovered !== null || unaffected,
    `frame-loop: the looping page never froze the app, or within ${RECOVERY_MS / 1000} s the app answers again on the same route with the Frame gone and the plugin paused`,
    outcome,
  );
  if (process.env.GITHUB_STEP_SUMMARY) {
    appendFileSync(
      process.env.GITHUB_STEP_SUMMARY,
      `A Frame page running \`while (true) {}\`: frozen=${outcome.frozen}, recovered via ${outcome.recovered ?? 'nothing'} (${JSON.stringify(outcome.last)}).\n\n`,
    );
  }
}

const alive = (pid: number) => {
  try {
    process.kill(pid, 0);
    return true;
  } catch (error) {
    return (error as NodeJS.ErrnoException).code === 'EPERM';
  }
};

async function reapDaemon() {
  if (daemonPid === undefined || !alive(daemonPid)) return;
  if (windows) spawnSync('taskkill', ['/pid', String(daemonPid), '/T', '/F']);
  else process.kill(daemonPid, 'SIGTERM');
  try {
    await until('the daemon to end', async () => !alive(daemonPid!), 15);
  } catch {
    if (!windows) process.kill(daemonPid, 'SIGKILL');
    check(!alive(daemonPid), 'no hestiad of the run is left running', daemonPid);
  }
}

try {
  if (session && !appStuck) {
    if (ownsDaemon) await daemon('daemon.stop', { stopProcesses: false }).catch(() => {});
    await webdriver('DELETE', `/session/${session}`, undefined, POLL_BOUND_MS).catch(() => {});
  }
} finally {
  for (const child of children) stop(child);
  await reapDaemon();
  if (!inCi) {
    try {
      rmSync(home, { recursive: true, force: true, maxRetries: 5 });
    } catch (error) {
      console.warn(`could not remove ${home}: ${error}`);
    }
  }
}

console.log(failures.length === 0 ? '\nisolation: all checks passed' : `\nisolation: ${failures.length} failed`);
process.exit(failures.length === 0 ? 0 : 1);
