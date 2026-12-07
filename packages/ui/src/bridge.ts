import { HestiaError } from './error';
import type { Fetched, FromWorker, ToWorker } from './protocol';
import type { Host } from './wire/client';

interface Pending {
  resolve(value: unknown): void;
  reject(failure: unknown): void;
}

export function createBridge(post: (message: FromWorker) => void) {
  let next = 0;
  const calls = new Map<number, Pending>();
  const subscriptions = new Map<number, (event: unknown) => void>();

  const host: Host = {
    call: (interfaceName, name, args) =>
      new Promise((resolve, reject) => {
        const call = next++;
        calls.set(call, { resolve, reject });
        post({
          type: 'call',
          call,
          interface: interfaceName,
          function: name,
          args,
        });
      }),
    subscribe(interfaceName, deliver) {
      const sub = next++;
      subscriptions.set(sub, deliver);
      post({ type: 'subscribe', sub, interface: interfaceName });
      return () => {
        if (subscriptions.delete(sub)) post({ type: 'unsubscribe', sub });
      };
    },
    fetch: (request) =>
      new Promise((resolve, reject) => {
        const call = next++;
        calls.set(call, {
          resolve: (value) => resolve(value as Fetched),
          reject,
        });
        post({ type: 'fetch', call, request });
      }),
    request: (root, name, args) =>
      new Promise((resolve, reject) => {
        const call = next++;
        calls.set(call, { resolve, reject });
        post({ type: 'request', call, root, name, args });
      }),
    run: (command, args) =>
      new Promise<unknown>((resolve, reject) => {
        const call = next++;
        calls.set(call, { resolve, reject });
        post({ type: 'run', call, command, args });
      }).then(() => undefined),
    navigate: (path) =>
      new Promise<unknown>((resolve, reject) => {
        const call = next++;
        calls.set(call, { resolve, reject });
        post({ type: 'navigate', call, path });
      }).then(() => undefined),
  };

  function receive(message: ToWorker) {
    if (message.type === 'reply') {
      const pending = calls.get(message.call);
      calls.delete(message.call);
      if (message.ok) pending?.resolve(message.value);
      else pending?.reject(HestiaError.fromWire(message.error));
    } else if (message.type === 'event') {
      subscriptions.get(message.sub)?.(message.event);
    }
  }

  return { host, receive };
}
