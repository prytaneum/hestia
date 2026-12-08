import { constants, createContext, runInContext } from 'node:vm';

export interface Registered {
  pages?: Record<string, unknown>;
  widgets?: Record<string, unknown>;
  actions?: Record<string, unknown>;
}

export const NAME = 'HestiaModule';
const TIMEOUT_MS = 5000;

const WORKER_GLOBALS = `
const inert = () => {};
globalThis.self = globalThis;
globalThis.setTimeout = globalThis.setInterval = globalThis.requestAnimationFrame = () => 0;
globalThis.clearTimeout = globalThis.clearInterval = globalThis.cancelAnimationFrame = inert;
globalThis.queueMicrotask = (task) => void Promise.resolve().then(task);
globalThis.structuredClone = (value) => JSON.parse(JSON.stringify(value));
globalThis.atob = globalThis.btoa = (text) => String(text);
globalThis.TextEncoder = class { encode() { return new Uint8Array(); } };
globalThis.TextDecoder = class { decode() { return ''; } };
globalThis.URL = class { constructor(href) { this.href = String(href); } toString() { return this.href; } };
globalThis.AbortController = class {
  signal = { aborted: false, addEventListener: inert, removeEventListener: inert };
  abort() { this.signal.aborted = true; }
};
`;

/**
 * Runs the built module once to read what it registers. The context is created with
 * `DONT_CONTEXTIFY`, so its global and every prototype reachable from it belong to the new realm
 * (a host-realm object would hand the module `Object.constructor` and with it `process` and the
 * filesystem); the worker's web globals are inert stand-ins defined inside it, and the timeout
 * covers microtasks too.
 */
export function load(code: string, timeout = TIMEOUT_MS): Registered {
  const context = createContext(constants.DONT_CONTEXTIFY, {
    microtaskMode: 'afterEvaluate',
  });
  let value: { default?: Registered } & Registered;
  try {
    runInContext(WORKER_GLOBALS, context);
    value = runInContext(`${code}\n;${NAME}`, context, { timeout });
  } catch (error) {
    throw new Error(
      `the module could not be loaded to read what it registers: ${error instanceof Error ? error.message : error}`,
    );
  }
  const plugin = value?.default ?? value;
  if (typeof plugin !== 'object' || plugin === null) {
    throw new Error('the module must export what `definePlugin` returned');
  }
  return plugin;
}
