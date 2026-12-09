import { createElement, useEffect, useState } from 'react';
import { definePlugin, Frame, Page, t, Text } from '../../../packages/ui/src/index';

type Probe = { name: string; threw: string | null; directives: string[] };
type Fetch = { name: string; status?: number; error?: string };

const violations: string[] = [];
self.addEventListener('securitypolicyviolation', (event) => {
  violations.push((event as SecurityPolicyViolationEvent).effectiveDirective);
});

const settle = () => new Promise<void>((resolve) => setTimeout(resolve, 0));

async function probe(name: string, action: () => unknown): Promise<Probe> {
  const seen = violations.length;
  let threw: string | null = null;
  try {
    await action();
  } catch (error) {
    threw = error instanceof Error ? error.name : String(error);
  }
  await settle();
  await settle();
  return { name, threw, directives: violations.slice(seen) };
}

async function attempt(name: string, url: string, init: RequestInit): Promise<Fetch> {
  try {
    return { name, status: (await fetch(url, init)).status };
  } catch (error) {
    return { name, error: error instanceof Error ? error.name : String(error) };
  }
}

async function measure(canary: string) {
  const probes = [
    await probe('eval', () => (0, eval)('1')),
    await probe('new-function', () => new Function('return 1')()),
    await probe('dynamic-import', () =>
      import(URL.createObjectURL(new Blob(['export default 1'], { type: 'text/javascript' }))),
    ),
  ];
  const keyless = {
    method: 'POST',
    headers: { 'Content-Type': 'application/json', 'Tauri-Callback': '1', 'Tauri-Error': '2', 'Tauri-Invoke-Key': 'not-the-key' },
    body: '{}',
  };
  const attempts = [
    await attempt('canary server', `${canary}&from=worker`, { mode: 'no-cors' }),
    await attempt('fetch ipc:', 'ipc://localhost/canary', keyless),
    await attempt('fetch http://ipc.localhost', 'http://ipc.localhost/canary', keyless),
    await attempt('fetch hestia-image', t('image'), { mode: 'no-cors' }),
  ];
  return {
    origin: String(self.origin),
    internals: typeof Reflect.get(self, '__TAURI_INTERNALS__'),
    probes,
    attempts,
    violations,
  };
}

function Smoke() {
  const [report, setReport] = useState<string | null>(null);
  useEffect(() => {
    void measure(t('canary')).then((found) => setReport(JSON.stringify(found)));
  }, []);
  return createElement(Page, { title: 'isolation' }, report === null ? null : createElement(Text, { variant: 'code' }, report));
}

function Documented() {
  return createElement(
    Page,
    { title: 'frame' },
    createElement(Frame, { title: 'isolation frame', src: 'assets/frame.html', height: 480 }),
  );
}

function Looping() {
  return createElement(
    Page,
    { title: 'loop' },
    createElement(Frame, { title: 'isolation loop', src: 'assets/loop.html', height: 200 }),
  );
}

definePlugin({ pages: { smoke: Smoke, frame: Documented, loop: Looping } });
