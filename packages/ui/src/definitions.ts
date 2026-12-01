import {
  choice,
  count,
  flag,
  list,
  name,
  optional,
  rows,
  type Shape,
  shape,
  type TypeOf,
  text,
} from './schema';

export interface Definition<
  P extends Shape = Shape,
  E extends Shape = Shape,
  C extends boolean = boolean,
> {
  readonly props: P;
  readonly events: E;
  readonly children: C;
}

const define = <
  P extends Shape,
  E extends Shape = Record<never, never>,
  C extends boolean = false,
>(
  props: P,
  options: { events?: E; children?: C } = {},
): Definition<P, E, C> => ({
  props,
  events: options.events ?? ({} as E),
  children: options.children ?? (false as C),
});

const tone = () => optional(choice('neutral', 'success', 'warning', 'danger'));
const gap = () => optional(choice('none', 'small', 'medium', 'large'));
const real = () => count(-1e15, 1e15);
const disabled = () => optional(flag());
const nothing = () => shape({});

export const definitions = {
  Page: define({ title: name() }, { children: true }),
  Stack: define(
    {
      direction: optional(choice('vertical', 'horizontal')),
      gap: gap(),
      align: optional(choice('start', 'center', 'end', 'stretch')),
    },
    { children: true },
  ),
  Grid: define(
    { columns: optional(count(1, 6)), gap: gap() },
    { children: true },
  ),
  Section: define({ title: name() }, { children: true }),
  Tabs: define(
    {
      label: name(),
      tabs: list(shape({ id: text(), label: name() })),
      value: text(),
    },
    { events: { change: shape({ id: text() }) }, children: true },
  ),
  Text: define(
    {
      variant: optional(choice('body', 'heading', 'caption', 'code')),
      tone: tone(),
    },
    { children: true },
  ),
  Table: define(
    {
      label: name(),
      rows: rows(),
      rowKey: text(),
      columns: list(shape({ key: text(), label: optional(text()) })),
      rowActions: optional(list(shape({ id: text(), label: name() }))),
    },
    { events: { rowAction: shape({ action: text(), key: text() }) } },
  ),
  List: define(
    {
      label: name(),
      items: list(
        shape({ id: text(), title: name(), description: optional(text()) }),
      ),
    },
    { events: { select: shape({ id: text() }) } },
  ),
  Badge: define({ tone: tone() }, { children: true }),
  Image: define({
    src: text(),
    alt: text(),
    width: optional(count(1, 4096)),
    height: optional(count(1, 4096)),
  }),
  Empty: define(
    { title: name(), description: optional(text()) },
    { children: true },
  ),
  Input: define(
    {
      label: name(),
      value: text(),
      type: optional(choice('text', 'number', 'email', 'url', 'search')),
      placeholder: optional(text()),
      disabled: disabled(),
    },
    { events: { input: shape({ value: text() }) } },
  ),
  Select: define(
    {
      label: name(),
      value: text(),
      options: list(shape({ value: text(), label: name() })),
      disabled: disabled(),
    },
    { events: { change: shape({ value: text() }) } },
  ),
  Switch: define(
    { label: name(), checked: flag(), disabled: disabled() },
    { events: { change: shape({ checked: flag() }) } },
  ),
  Checkbox: define(
    { label: name(), checked: flag(), disabled: disabled() },
    { events: { change: shape({ checked: flag() }) } },
  ),
  Slider: define(
    {
      label: name(),
      value: real(),
      min: real(),
      max: real(),
      step: optional(real()),
      disabled: disabled(),
    },
    { events: { change: shape({ value: real() }) } },
  ),
  Button: define(
    {
      label: name(),
      icon: optional(text()),
      iconOnly: optional(flag()),
      variant: optional(choice('primary', 'secondary', 'danger')),
      disabled: disabled(),
      confirm: optional(shape({ title: name(), message: optional(text()) })),
    },
    { events: { press: nothing() } },
  ),
  Dialog: define(
    { title: name(), open: flag() },
    { events: { close: nothing() }, children: true },
  ),
  Copy: define(
    { label: name(), value: text() },
    { events: { copied: nothing() } },
  ),
  Frame: define({
    title: name(),
    src: text(),
    height: optional(count(1, 4096)),
  }),
} as const;

export type Name = keyof typeof definitions;

export type Handlers<E extends Shape> = {
  [K in keyof E & string as `on${Capitalize<K>}`]?: (
    detail: TypeOf<E[K]>,
  ) => void;
};

export const tagOf = (element: string) =>
  `hestia-${element.replace(/[A-Z]/g, (c, i) => (i ? '-' : '') + c.toLowerCase())}`;

export const handlerOf = (event: string) =>
  `on${event[0].toUpperCase()}${event.slice(1)}`;
