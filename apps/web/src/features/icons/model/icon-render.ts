import type { GeneratedIcon } from '@/api/instance';

import { backgroundVariable, symbolUrl } from './icon';
import { decode, invalidIcon, OUTPUT_SIZE } from './icon-crop';

const COLOR = /#[\da-f]{3,8}/gi;

export async function renderIcon({
  background,
  symbol,
}: GeneratedIcon): Promise<string> {
  const canvas = document.createElement('canvas');
  canvas.width = OUTPUT_SIZE;
  canvas.height = OUTPUT_SIZE;
  const context = canvas.getContext('2d');
  const src = symbolUrl(symbol);
  const colors = getComputedStyle(document.documentElement)
    .getPropertyValue(backgroundVariable(background))
    .match(COLOR);
  if (!context || !src || !colors) throw invalidIcon;

  const gradient = context.createLinearGradient(0, 0, 0, OUTPUT_SIZE);
  for (const [index, color] of colors.entries()) {
    gradient.addColorStop(index / Math.max(colors.length - 1, 1), color);
  }
  context.fillStyle = gradient;
  context.fillRect(0, 0, OUTPUT_SIZE, OUTPUT_SIZE);
  context.drawImage(await decode(src), 0, 0, OUTPUT_SIZE, OUTPUT_SIZE);
  return canvas.toDataURL('image/png');
}
