import type { ServerProperty } from '@/api';

export type PropertyControl = 'toggle' | 'number' | 'text';

export function propertyControl(property: ServerProperty): PropertyControl {
  const sample = property.default ?? property.value;
  if (sample === 'true' || sample === 'false') return 'toggle';
  if (/^-?\d+$/.test(sample)) return 'number';
  return 'text';
}

export function matchProperties(
  properties: ServerProperty[],
  query: string,
): ServerProperty[] {
  const needle = query.trim().toLowerCase();
  return properties.filter(({ key }) => key.toLowerCase().includes(needle));
}
