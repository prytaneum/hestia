import './shim';
import {
  BatchingRemoteConnection,
  type RemoteRootElement,
} from '@remote-dom/core/elements';
import { type ComponentType, createElement, useSyncExternalStore } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { createBridge } from './bridge';
import { type ConsoleTarget, forwardConsole } from './console';
import { ContextProvider, RootContext } from './context';
import { ROOT_TAG } from './elements';
import {
  environment,
  environmentVersion,
  setEnvironment,
  watchEnvironment,
} from './environment';
import { hello } from './hello';
import { createListeners, type Tree } from './listeners';
import type { Plugin } from './plugin';
import type { Entry, Environment, FromWorker, ToWorker } from './protocol';
import { bind, usedPackages } from './wire/client';

interface Mounted {
  root: Root;
  tree: Tree;
}

function Contribution(props: {
  component: ComponentType;
  entry: Entry | null;
  root: string;
}) {
  useSyncExternalStore(watchEnvironment, environmentVersion);
  const { appearance, locale, direction } = environment();
  return createElement(
    RootContext.Provider,
    { value: props.root },
    createElement(
      ContextProvider.Provider,
      { value: { appearance, locale, direction, entry: props.entry } },
      createElement(props.component),
    ),
  );
}

export function run(plugin: Plugin, port: MessagePort, initial: Environment) {
  setEnvironment(initial);
  const post = (message: FromWorker) => port.postMessage(message);
  const bridge = createBridge(post);
  bind(bridge.host);

  const mounted = new Map<string, Mounted>();
  const listeners = createListeners();

  const unmount = (root: string) => {
    const found = mounted.get(root);
    if (!found) return;
    mounted.delete(root);
    found.root.unmount();
    found.tree.dispose();
  };

  function mount(message: Extract<ToWorker, { type: 'render' }>) {
    const { root, kind, id, entry } = message;
    const component = (kind === 'page' ? plugin.pages : plugin.widgets)?.[id];
    if (!component) {
      post({ type: 'failed', root, reason: `no ${kind} named ${id}` });
      return;
    }
    unmount(root);
    const tree = listeners.tree();
    const element = document.createElement(ROOT_TAG) as RemoteRootElement;
    element.connect(
      new BatchingRemoteConnection({
        mutate(records) {
          if (mounted.get(root)?.tree !== tree) return;
          post({ type: 'mutate', root, records: tree.translate(records) });
        },
        call: () => {
          throw new Error('remote methods are not used');
        },
      }),
    );
    const reactRoot = createRoot(element);
    mounted.set(root, { root: reactRoot, tree });
    reactRoot.render(createElement(Contribution, { component, entry, root }));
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
        listeners.invoke(data.id, data.args);
        break;
      default:
        bridge.receive(data);
    }
  };

  post({ type: 'hello', hello: hello(usedPackages()) });

  return () => {
    for (const root of [...mounted.keys()]) unmount(root);
    port.close();
  };
}

interface Scope {
  console: ConsoleTarget;
  addEventListener(
    type: 'message',
    listener: (event: MessageEvent) => void,
    options: { once: true },
  ): void;
}

export function serve(plugin: Plugin, scope: Scope) {
  const queued: FromWorker[] = [];
  let post: (message: FromWorker) => void = (message) =>
    void queued.push(message);
  forwardConsole(scope.console, (message) => post(message));
  scope.addEventListener(
    'message',
    ({ data, ports: [port] }) => {
      if (data?.type !== 'start' || !port) return;
      run(plugin, port, data.environment);
      post = (message) => port.postMessage(message);
      for (const message of queued.splice(0)) post(message);
    },
    { once: true },
  );
}
