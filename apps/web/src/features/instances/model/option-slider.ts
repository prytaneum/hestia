import { formatPercent } from '@/lib/format';
import { m } from '@/paraglide/messages.js';
import { getLocale } from '@/paraglide/runtime.js';

import type { SliderControl } from './game-options';

const FOV_CENTER = 70;
const FOV_RANGE = 40;
const PRECISION = 1e6;

export function sliderPosition(control: SliderControl, raw: string): number {
  const value = Number(raw);
  if (!Number.isFinite(value)) return control.min;
  const position =
    control.format === 'degrees'
      ? Math.round(value * FOV_RANGE + FOV_CENTER)
      : value;
  return Math.min(control.max, Math.max(control.min, position));
}

export function sliderValue(control: SliderControl, position: number): string {
  const value =
    control.format === 'degrees'
      ? (position - FOV_CENTER) / FOV_RANGE
      : position;
  return String(Math.round(value * PRECISION) / PRECISION);
}

export function formatSlider(control: SliderControl, position: number): string {
  switch (control.format) {
    case 'percent':
      return formatPercent(position);
    case 'degrees':
      return `${position}°`;
    case 'chunks':
      return m['app.instances.sync.unit.chunks']({ count: String(position) });
    case 'seconds':
      return new Intl.NumberFormat(getLocale(), {
        style: 'unit',
        unit: 'second',
        unitDisplay: 'narrow',
        maximumFractionDigits: 2,
      }).format(position);
    case 'fps':
      return position >= control.max
        ? m['app.instances.sync.unit.unlimited']()
        : m['app.instances.sync.unit.fps']({ count: String(position) });
    case 'gui_scale':
      return position === 0
        ? m['app.instances.sync.unit.auto']()
        : String(position);
    case 'number':
      return new Intl.NumberFormat(getLocale(), {
        maximumFractionDigits: 2,
      }).format(position);
  }
}
