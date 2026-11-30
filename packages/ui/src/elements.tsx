import './shim';
import {
  createRemoteElement,
  RemoteRootElement,
} from '@remote-dom/core/elements';
import { createElement, type ReactNode, useEffect, useRef } from 'react';
import { type Definition, definitions, handlerOf, tagOf } from './definitions';
import type { Infer, Shape, TypeOf } from './schema';

export const ROOT_TAG = 'hestia-root';

function register(tag: string, element: CustomElementConstructor) {
  if (!customElements.get(tag)) customElements.define(tag, element);
}

register(ROOT_TAG, RemoteRootElement);
for (const [name, definition] of Object.entries(definitions)) {
  register(
    tagOf(name),
    createRemoteElement({
      properties: Object.keys(definition.props),
      events: Object.keys(definition.events),
    }),
  );
}

type Handlers<E extends Shape> = {
  [K in keyof E & string as `on${Capitalize<K>}`]?: (
    detail: TypeOf<E[K]>,
  ) => void;
};

export type Props<D extends Definition> =
  D extends Definition<infer P, infer E>
    ? Infer<P> &
        Handlers<E> &
        (D['children'] extends true ? { children?: ReactNode } : unknown)
    : never;

type Loose = Record<string, unknown>;
type Listener = (detail: unknown) => void;

interface RemoteProps {
  tag: string;
  events: string[];
  props: Loose;
}

function Remote({ tag, events, props }: RemoteProps) {
  const { children, ...rest } = props;
  const node = useRef<HTMLElement>(null);
  const latest = useRef(rest);
  latest.current = rest;
  const handled = events.filter(
    (e) => typeof rest[handlerOf(e)] === 'function',
  );

  // biome-ignore lint/correctness/useExhaustiveDependencies: `handled` is the dependency; the handlers are read through `latest`
  useEffect(() => {
    const element = node.current;
    if (!element) return;
    const added = handled.map((event) => {
      const listener = (e: Event) =>
        (latest.current[handlerOf(event)] as Listener | undefined)?.(
          (e as CustomEvent).detail,
        );
      element.addEventListener(event, listener);
      return [event, listener] as const;
    });
    return () => {
      for (const [event, listener] of added) {
        element.removeEventListener(event, listener);
      }
    };
  }, [handled.join()]);

  const properties = Object.fromEntries(
    Object.entries(rest).filter(
      ([key]) => !events.some((event) => handlerOf(event) === key),
    ),
  );
  return createElement(
    tag,
    { ref: node, ...properties },
    children as ReactNode,
  );
}

export type Components = {
  [N in keyof typeof definitions]: (
    props: Props<(typeof definitions)[N]>,
  ) => ReactNode;
};

const components = Object.fromEntries(
  Object.entries(definitions).map(([name, definition]) => {
    const tag = tagOf(name);
    const events = Object.keys(definition.events);
    return [
      name,
      (props: Loose) => createElement(Remote, { tag, events, props }),
    ];
  }),
) as unknown as Components;

export const {
  Page,
  Stack,
  Grid,
  Section,
  Tabs,
  Text,
  Table,
  List,
  Badge,
  Image,
  Empty,
  Input,
  Select,
  Switch,
  Checkbox,
  Slider,
  Button,
  Dialog,
  Copy,
  Frame,
} = components;
