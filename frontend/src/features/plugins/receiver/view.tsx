import { definitions, type Environment, handlerOf } from '@hestia/ui/host';
import { WarningCircleIcon } from '@phosphor-icons/react';
import { ROOT_ID } from '@remote-dom/core';
import {
  type ComponentType,
  useEffect,
  useLayoutEffect,
  useRef,
  useSyncExternalStore,
} from 'react';
import { Empty } from '@/components/layout/empty';
import { m } from '@/paraglide/messages.js';
import { DRAWN, PluginBundle, Source, SourceIcon } from './elements';
import type { Receiver } from './receiver';
import { isElement, type RemoteChild } from './tree';

type Loose = Record<string, unknown>;

const anchorOf = (root: string, node: string) => `${root}/${node}`;

function Draw({
  node,
  root,
  receiver,
}: {
  node: RemoteChild;
  root: string;
  receiver: Receiver;
}) {
  if (!isElement(node)) return node.text;
  if (!node.drawn || node.name === undefined) return null;
  const { name } = node;
  const handlers = Object.fromEntries(
    Object.entries(node.events).map(([event, listener]) => [
      handlerOf(event),
      (detail: unknown) => receiver.invoke(listener, detail),
    ]),
  );
  const Component = DRAWN[name] as ComponentType<Loose>;
  return (
    <Component
      {...node.props}
      {...handlers}
      anchor={{ 'data-remote': anchorOf(root, node.id) }}
    >
      {definitions[name].children
        ? node.children.map((child) => (
            <Draw key={child.id} node={child} root={root} receiver={receiver} />
          ))
        : undefined}
    </Component>
  );
}

const anchors = () => [
  ...document.querySelectorAll<HTMLElement>('[data-remote]'),
];

export function RemoteRootView({
  receiver,
  root,
  plugin,
  icon,
  environment,
}: {
  receiver: Receiver;
  root: string;
  plugin: string;
  icon?: string;
  environment: Pick<Environment, 'direction' | 'locale'>;
}) {
  useSyncExternalStore(receiver.subscribe, () => receiver.version);
  const container = useRef<HTMLDivElement>(null);
  const found = receiver.root(root);
  const tree = found?.tree;

  useEffect(() => {
    if (!tree) return;
    tree.focus = () => {
      const focused =
        document.activeElement?.closest<HTMLElement>('[data-remote]')?.dataset
          .remote;
      return focused?.startsWith(`${root}/`)
        ? focused.slice(root.length + 1)
        : undefined;
    };
    return () => {
      tree.focus = undefined;
    };
  }, [tree, root]);

  // A removed or undrawn focused node drops focus to the document body.
  useLayoutEffect(() => {
    const ancestor = tree?.takeRefocus();
    const active = document.activeElement;
    if (ancestor === undefined || (active && active !== document.body)) return;
    const target =
      ancestor === ROOT_ID
        ? container.current
        : anchors().find(
            (el) => el.dataset.remote === anchorOf(root, ancestor),
          );
    if (!target) return;
    if (
      !target.matches('a[href], button, input, select, textarea, [tabindex]')
    ) {
      target.tabIndex = -1;
    }
    target.focus({ preventScroll: true });
  });

  if (receiver.refused) {
    return (
      <div role="alert">
        <Empty tone="destructive" icon={WarningCircleIcon}>
          {m['plugin.ui.refused']({ plugin })}
        </Empty>
      </div>
    );
  }
  if (found?.failure) {
    return (
      <div role="alert">
        <Empty tone="destructive" icon={WarningCircleIcon}>
          {found.failure.kind === 'limit'
            ? m['plugin.ui.closed']({ plugin })
            : m['plugin.ui.failed']({ plugin })}
        </Empty>
      </div>
    );
  }
  if (!tree) return null;

  return (
    <PluginBundle value={receiver}>
      <Source value={plugin}>
        <SourceIcon value={icon}>
          <div
            ref={container}
            dir={environment.direction}
            lang={environment.locale}
            className="outline-none"
          >
            {tree.children.map((child) => (
              <Draw
                key={child.id}
                node={child}
                root={root}
                receiver={receiver}
              />
            ))}
          </div>
        </SourceIcon>
      </Source>
    </PluginBundle>
  );
}
