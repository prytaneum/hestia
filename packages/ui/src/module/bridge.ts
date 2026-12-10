import { HestiaError } from '../shared/error';
import type { Fetched, FromWorker, ToWorker } from '../shared/protocol';
import type { Host } from '../wire/client';

interface Pending {
  resolve(value: unknown): void;
  reject(failure: unknown): void;
}

export function createBridge(post: (message: FromWorker) => void) {
  let next = 0;
  const calls = new Map<number, Pending>();
  const subscriptions = new Map<number, (event: unknown) => void>();

  /** Posts a message the host answers with a `reply` naming the same call. */
  const ask = (message: (call: number) => FromWorker) =>
    new Promise<unknown>((resolve, reject) => {
      const call = next++;
      calls.set(call, { resolve, reject });
      post(message(call));
    });
  const done = () => {};

  const host: Host = {
    call: (interfaceName, name, args) =>
      ask((call) => ({
        type: 'call',
        call,
        interface: interfaceName,
        function: name,
        args,
      })),
    subscribe(interfaceName, deliver) {
      const sub = next++;
      subscriptions.set(sub, deliver);
      post({ type: 'subscribe', sub, interface: interfaceName });
      return () => {
        if (subscriptions.delete(sub)) post({ type: 'unsubscribe', sub });
      };
    },
    fetch: (request) =>
      ask((call) => ({ type: 'fetch', call, request })) as Promise<Fetched>,
    request: (root, name, args) =>
      ask((call) => ({ type: 'request', call, root, name, args })),
    run: (command, args) =>
      ask((call) => ({ type: 'run', call, command, args })).then(done),
    navigate: (path) =>
      ask((call) => ({ type: 'navigate', call, path })).then(done),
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
