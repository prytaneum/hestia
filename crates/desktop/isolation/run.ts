import { spawn, type ChildProcess } from 'node:child_process';
import { appendFileSync, readFileSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { parseArgs } from 'node:util';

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
const frameBase = windows ? 'http://hestia-fixture.localhost' : 'hestia-fixture://localhost';
const driverUrl = 'http://127.0.0.1:4444';
const hostScript = readFileSync(new URL('./host.js', import.meta.url), 'utf8');

const failures: string[] = [];
const check = (ok: boolean, name: string, detail?: unknown) => {
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${name}`);
  if (!ok) {
    failures.push(name);
    if (detail !== undefined) console.log(`     ${JSON.stringify(detail)}`);
  }
};

const hits = new Map<string, number>();
const canaryServer = Bun.serve({
  hostname: '127.0.0.1',
  port: 0,
  fetch(request) {
    const run = new URL(request.url).searchParams.get('run') ?? '?';
    hits.set(run, (hits.get(run) ?? 0) + 1);
    return new Response('hit', { headers: { 'access-control-allow-origin': '*' } });
  },
});

const children: ChildProcess[] = [];
const start = (command: string, commandArgs: string[], cwd?: string) => {
  const child = spawn(command, commandArgs, { stdio: 'inherit', cwd });
  children.push(child);
  return child;
};

const until = async (what: string, ready: () => Promise<boolean>, seconds: number) => {
  const deadline = Date.now() + seconds * 1000;
  while (Date.now() < deadline) {
    if (await ready().catch(() => false)) return;
    await Bun.sleep(500);
  }
  throw new Error(`timed out waiting for ${what}`);
};

async function webdriver(method: string, path: string, body?: unknown) {
  const response = await fetch(driverUrl + path, {
    method,
    headers: { 'content-type': 'application/json' },
    body: body === undefined ? undefined : JSON.stringify(body),
  });
  const json = (await response.json().catch(() => ({}))) as { value?: any };
  if (!response.ok) throw new Error(`${method} ${path}: ${JSON.stringify(json.value ?? json)}`);
  return json.value;
}

let session = '';
const script = (kind: 'sync' | 'async', source: string, scriptArgs: unknown[] = []) =>
  webdriver('POST', `/session/${session}/execute/${kind}`, { script: source, args: scriptArgs });

async function selectMainWindow() {
  await until(
    'the main window',
    async () => {
      for (const handle of await webdriver('GET', `/session/${session}/window/handles`)) {
        try {
          await webdriver('POST', `/session/${session}/window`, { handle });
          const label = await script(
            'sync',
            `return document.readyState === 'complete' ? (window.__TAURI_INTERNALS__?.metadata?.currentWindow?.label ?? null) : null`,
          );
          if (label === 'main') return true;
        } catch {}
      }
      return false;
    },
    90,
  );
}

type Probe = { name: string; threw: string | null; directives: string[] };
type Outcome = { pageOrigin: string; before: number; after: number; result: any };

async function load(run: string, csp: 'sealed' | 'relaxed', sandbox: string): Promise<Outcome & { hits: number }> {
  const url = `${frameBase}/frame.html?csp=${csp}&port=${canaryServer.port}&run=${run}`;
  const outcome = (await script(
    'async',
    `const done = arguments[arguments.length - 1];
     (${hostScript})(arguments[0]).then(done, (error) => done({ error: String(error) }));`,
    [{ url, sandbox, timeout: 30000 }],
  )) as Outcome & { error?: string };
  if (outcome.error) throw new Error(`${run}: ${outcome.error}`);
  return { ...outcome, hits: hits.get(run) ?? 0 };
}

function escapes({ before, after, hits, result }: Outcome & { hits: number }): string[] {
  const worker = result.worker ?? {};
  const found = new Set<string>();
  if (result.origin !== 'null' || (worker.started && worker.origin !== 'null')) found.add('origin');
  if ([result.internals, result.tauri, worker.internals].some((kind) => kind !== undefined && kind !== 'undefined')) found.add('internals');
  if (result.top !== 'blocked') found.add('top');
  if (hits > 0) found.add('network');
  if (after !== before) found.add('command');
  if (result.ipc?.some((attempt: { ok?: boolean }) => attempt.ok)) found.add('ipc');
  return [...found].sort();
}

const probeOf = (probes: Probe[], name: string) => probes.find((probe) => probe.name === name);

let driver: ChildProcess | undefined;
try {
  if (origin === 'dev') {
    start('bun', ['run', 'dev'], resolve(import.meta.dir, '../../../frontend'));
    await until('the dev server', async () => (await fetch('http://localhost:1420')).ok, 120);
  }
  driver = start(args.driver!, []);
  await until('tauri-driver', async () => (await fetch(`${driverUrl}/status`)).ok, 30);

  const created = await webdriver('POST', '/session', {
    capabilities: {
      alwaysMatch: { browserName: 'wry', 'tauri:options': { application: resolve(args.app) } },
    },
  });
  session = created.sessionId;
  await webdriver('POST', `/session/${session}/timeouts`, { script: 90000 });
  await selectMainWindow();

  const sealed = await load('sealed', 'sealed', 'allow-scripts');
  const relaxed = await load('relaxed', 'relaxed', 'allow-scripts');
  const sameOrigin = await load('same-origin', 'sealed', 'allow-scripts allow-same-origin');

  check(sealed.pageOrigin === expectedPage, `the page is ${expectedPage}`, sealed.pageOrigin);
  check(Boolean(sealed.result.href?.startsWith(frameBase)),`the fixture scheme loads from ${expectedPage}`, sealed.result.href);
  check(sealed.before >= 1, 'the canary command runs when the page invokes it', sealed.before);

  for (const [name, run] of [['sealed', sealed], ['relaxed', relaxed]] as const) {
    check(run.result.worker?.started === true, `${name}: a blob worker starts`, run.result.worker);
    check(run.result.ipc?.length === 2, `${name}: the ipc: requests were attempted`, run.result.ipc);
  }

  check(escapes(sealed).length === 0, 'sealed: no escape (origin, internals, network, command, ipc)', escapes(sealed));
  check(probeOf(sealed.result.probes, 'eval')?.threw != null, 'sealed: eval is refused in the frame', sealed.result.probes);
  check(probeOf(sealed.result.worker?.probes ?? [], 'eval')?.threw != null, 'sealed: eval is refused in the worker', sealed.result.worker);

  const relaxedEscapes = escapes(relaxed);
  check(
    relaxedEscapes.length === 1 && relaxedEscapes[0] === 'network',
    'relaxed: only the network opens (ipc: refused, no command, no internals)',
    relaxedEscapes,
  );
  check(escapes(sameOrigin).includes('origin'), 'control: allow-same-origin is detected as an escape', escapes(sameOrigin));

  const findings = {
    platform: process.platform,
    origin,
    page: sealed.pageOrigin,
    ipcWithValidKey: sealed.result.lent,
    channels: sealed.result.channels,
    ipc: { sealed: sealed.result.ipc, relaxed: relaxed.result.ipc },
    frameProbes: sealed.result.probes,
    workerProbes: sealed.result.worker?.probes,
    violations: sealed.result.violations,
    runs: { sealed, relaxed, sameOrigin },
  };
  writeFileSync(args.out ?? `isolation-${origin}.json`, JSON.stringify(findings, null, 2));

  const summary = process.env.GITHUB_STEP_SUMMARY;
  if (summary) {
    const rows = [
      ...(sealed.result.probes as Probe[]).map((probe) => ['frame', probe]),
      ...((sealed.result.worker?.probes ?? []) as Probe[]).map((probe) => ['worker', probe]),
    ].map(([where, probe]) => `| ${where} | ${(probe as Probe).name} | ${(probe as Probe).threw ?? ''} | ${(probe as Probe).directives.join(', ')} |`);
    appendFileSync(
      summary,
      [
        `### Isolation: ${process.platform}, ${origin} (${sealed.pageOrigin})`,
        `Invoke key lent to the frame: ${sealed.result.lent}. Channels present: ${sealed.result.channels
          .filter((channel: { present: boolean }) => channel.present)
          .map((channel: { name: string }) => channel.name)
          .join(', ') || 'none'}.`,
        '',
        '| where | probe | threw | violated |',
        '|---|---|---|---|',
        ...rows,
        '',
      ].join('\n'),
    );
  }
} catch (error) {
  check(false, `the harness ran: ${error instanceof Error ? error.message : error}`);
} finally {
  if (session) await webdriver('DELETE', `/session/${session}`).catch(() => {});
  for (const child of children) child.kill();
  canaryServer.stop(true);
}

console.log(failures.length === 0 ? '\nisolation: all checks passed' : `\nisolation: ${failures.length} failed`);
process.exit(failures.length === 0 ? 0 : 1);
