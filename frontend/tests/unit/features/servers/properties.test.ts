import { expect, it } from 'vitest';
import type { ServerProperty } from '@/api';
import { propertyControl } from '@/features/servers/lib';

const property = (over: Partial<ServerProperty>): ServerProperty => ({
  key: 'some-key',
  value: '',
  managed: false,
  secret: false,
  locked: false,
  ...over,
});

it.each([
  [{ default: 'true' }, 'toggle'],
  [{ default: '-1' }, 'number'],
  [{ default: 'world' }, 'text'],
  [{ default: '' }, 'text'],
  [{ default: 'false', value: 'maybe' }, 'toggle'],
  [{ value: 'true' }, 'toggle'],
  [{ value: 'leftover' }, 'text'],
])(
  'reads the control off the default, else the value: %j is a %s',
  (over, control) => {
    expect(propertyControl(property(over))).toBe(control);
  },
);
