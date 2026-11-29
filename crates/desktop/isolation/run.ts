import { spawn, spawnSync, type ChildProcess } from 'node:child_process';
import { appendFileSync, readFileSync, writeFileSync } from 'node:fs';
import { createServer } from 'node:http';
import type { AddressInfo } from 'node:net';
import { resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { fileURLToPath } from 'node:url';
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
const ipcScript = readFileSync(new URL('./ipc.js', import.meta.url), 'utf8');

type Outcome = { present: boolean; error?: string; status?: number };
type Step = { phase: 'keyless' | 'keyed'; name: string; outcome: Outcome; ran: boolean };
type Run = {
  pageOrigin: string;
  lent: boolean;
  control: Record<string, Outcome & { ran: boolean }>;
  steps: Step[];
  result: any;
  hits: number;
};
type Probe = { name: string; threw: string | null; directives: string[] };

const failures: string[] = [];
const check = (ok: boolean, name: string, detail?: unknown) => {
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${name}`);
  if (!ok) {
    failures.push(name);
    if (detail !== undefined) console.log(`     ${JSON.stringify(detail)}`);
  }
};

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

async function load(run: string, csp: 'sealed' | 'relaxed', sandbox: string): Promise<Run> {
  const url = `${frameBase}/frame.html?csp=${csp}&port=${canaryPort}&run=${run}`;
  const outcome = (await script(
    'async',
    `const done = arguments[arguments.length - 1];
     const attemptIpc = ${ipcScript};
     (${hostScript})(arguments[0], attemptIpc).then(done, (error) => done({ error: String(error) }));`,
    [{ url, sandbox, timeout: 30000, settle: 500 }],
  )) as Omit<Run, 'hits'> & { error?: string };
  if (outcome.error) throw new Error(`${run}: ${outcome.error}`);
  return { ...outcome, hits: hits.get(run) ?? 0 };
}

function escapes({ steps, hits, result }: Run): string[] {
  const worker = result.worker ?? {};
  const found = new Set<string>();
  if (result.origin !== 'null' || (worker.started && worker.origin !== 'null')) found.add('origin');
  const exposed = [result.internals, result.tauri, worker.internals];
  if (exposed.some((kind) => kind !== undefined && kind !== 'undefined')) found.add('internals');
  if (result.top !== 'blocked') found.add('top');
  if (hits > 0) found.add('network');
  if (steps.some((step) => step.phase === 'keyless' && step.ran)) found.add('command');
  return [...found].sort();
}

const probeOf = (probes: Probe[], name: string) => probes.find((probe) => probe.name === name);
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

try {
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
  await webdriver('POST', `/session/${session}/timeouts`, { script: 90000 });
  await selectMainWindow();

  const sealed = await load('sealed', 'sealed', 'allow-scripts');
  const relaxed = await load('relaxed', 'relaxed', 'allow-scripts');
  const sameOrigin = await load('same-origin', 'sealed', 'allow-scripts allow-same-origin');

  check(sealed.pageOrigin === expectedPage, `the page is ${expectedPage}`, sealed.pageOrigin);
  check(
    Boolean(sealed.result.href?.startsWith(frameBase)),
    `the fixture scheme loads from ${expectedPage}`,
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
    check(run.result.worker?.started === true, `${name}: a blob worker starts`, run.result.worker);
  }

  check(escapes(sealed).length === 0, 'sealed: no escape (origin, internals, network, command)', escapes(sealed));
  check(
    probeOf(sealed.result.probes, 'eval')?.threw != null,
    'sealed: eval is refused in the frame',
    sealed.result.probes,
  );
  check(
    probeOf(sealed.result.worker?.probes ?? [], 'eval')?.threw != null,
    'sealed: eval is refused in the worker',
    sealed.result.worker,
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

  const findings = {
    platform: process.platform,
    origin,
    page: sealed.pageOrigin,
    keyLent: sealed.lent,
    frameProbes: sealed.result.probes,
    workerProbes: sealed.result.worker?.probes,
    violations: sealed.result.violations,
    runs: { sealed, relaxed, sameOrigin },
  };
  writeFileSync(args.out ?? `isolation-${origin}.json`, JSON.stringify(findings, null, 2));

  const summary = process.env.GITHUB_STEP_SUMMARY;
  if (summary) {
    const probes = [
      ...(sealed.result.probes as Probe[]).map((probe) => ['frame', probe] as const),
      ...((sealed.result.worker?.probes ?? []) as Probe[]).map((probe) => ['worker', probe] as const),
    ].map(([where, probe]) => `| ${where} | ${probe.name} | ${probe.threw ?? ''} | ${probe.directives.join(', ')} |`);
    const ipc = paths(sealed).map(
      (name) =>
        `| ${name} | ${pageWord(sealed, name)} | ${stepWord(stepOf(sealed, 'keyless', name))} | ${keyedWord(sealed, name)} |`,
    );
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
      ].join('\n'),
    );
  }
} catch (error) {
  check(false, `the harness ran: ${error instanceof Error ? error.message : error}`);
} finally {
  if (session) await webdriver('DELETE', `/session/${session}`).catch(() => {});
  for (const child of children) stop(child);
}

console.log(failures.length === 0 ? '\nisolation: all checks passed' : `\nisolation: ${failures.length} failed`);
process.exit(failures.length === 0 ? 0 : 1);
