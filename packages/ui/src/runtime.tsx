import './shim';
import { BatchingRemoteConnection } from '@remote-dom/core/elements';
import { type ComponentType, createElement, useSyncExternalStore } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { createBridge } from './bridge';
import { ContextProvider } from './context';
import { ROOT_TAG } from './elements';
import {
  environment,
  environmentVersion,
  setEnvironment,
  watchEnvironment,
} from './environment';
import { hello } from './hello';
import type { Plugin } from './plugin';
import {
  type Entry,
  type Environment,
  type FromWorker,
  mapListeners,
  type ToWorker,
} from './protocol';
import { bind } from './wire/client';

interface Mounted {
  root: Root;
  listeners: Set<number>;
}

function Contribution(props: {
  component: ComponentType;
  entry: Entry | null;
}) {
  useSyncExternalStore(watchEnvironment, environmentVersion);
  const { appearance, locale, direction } = environment();
  return createElement(
    ContextProvider.Provider,
    { value: { appearance, locale, direction, entry: props.entry } },
    createElement(props.component),
  );
}

export function run(plugin: Plugin, port: MessagePort, initial: Environment) {
  setEnvironment(initial);
  const post = (message: FromWorker) => port.postMessage(message);
  const bridge = createBridge(post);
  bind(bridge.host);

  const mounted = new Map<string, Mounted>();
  const listeners = new Map<number, (...args: never[]) => unknown>();
  const ids = new WeakMap<object, number>();
  let nextListener = 0;

  const unmount = (root: string) => {
    const found = mounted.get(root);
    if (!found) return;
    mounted.delete(root);
    found.root.unmount();
    for (const id of found.listeners) listeners.delete(id);
  };

  function mount(message: Extract<ToWorker, { type: 'render' }>) {
    const { root, kind, id, entry } = message;
    const component = (kind === 'page' ? plugin.pages : plugin.widgets)?.[id];
    if (!component) {
      post({ type: 'failed', root, reason: `no ${kind} named ${id}` });
      return;
    }
    unmount(root);
    const owned = new Set<number>();
    const element = document.createElement(ROOT_TAG) as HTMLElement & {
      connect(connection: BatchingRemoteConnection): void;
    };
    element.connect(
      new BatchingRemoteConnection({
        mutate: (records) =>
          post({
            type: 'mutate',
            root,
            records: mapListeners(records, (listener) => {
              const fn = listener as (...args: never[]) => unknown;
              const known = ids.get(fn) ?? nextListener++;
              ids.set(fn, known);
              listeners.set(known, fn);
              owned.add(known);
              return known;
            }),
          }),
        call: () => {
          throw new Error('remote methods are not used');
        },
      }),
    );
    const reactRoot = createRoot(element);
    mounted.set(root, { root: reactRoot, listeners: owned });
    reactRoot.render(createElement(Contribution, { component, entry }));
  }

  function act(message: Extract<ToWorker, { type: 'action' }>) {
    const { call, id, entry } = message;
    const action = plugin.actions?.[id];
    if (!action) {
      post({ type: 'done', call, error: `no action named ${id}` });
      return;
    }
    Promise.resolve()
      .then(() => action({ entry }))
      .then(
        () => post({ type: 'done', call }),
        (failure: unknown) =>
          post({
            type: 'done',
            call,
            error:
              failure instanceof Error ? failure.message : 'the action failed',
          }),
      );
  }

  port.onmessage = ({ data }: MessageEvent<ToWorker>) => {
    switch (data.type) {
      case 'ping':
        post({ type: 'pong' });
        break;
      case 'environment':
        setEnvironment(data.environment);
        break;
      case 'render':
        mount(data);
        break;
      case 'unmount':
        unmount(data.root);
        break;
      case 'action':
        act(data);
        break;
      case 'fn':
        listeners.get(data.id)?.(...(data.args as never[]));
        break;
      default:
        bridge.receive(data);
    }
  };

  post({ type: 'hello', hello: hello() });

  return () => {
    for (const root of [...mounted.keys()]) unmount(root);
    port.close();
  };
}

interface Scope {
  addEventListener(
    type: 'message',
    listener: (event: MessageEvent) => void,
    options: { once: true },
  ): void;
}

export function serve(plugin: Plugin, scope: Scope) {
  scope.addEventListener(
    'message',
    ({ data, ports: [port] }) => {
      if (data?.type === 'start' && port) run(plugin, port, data.environment);
    },
    { once: true },
  );
}
