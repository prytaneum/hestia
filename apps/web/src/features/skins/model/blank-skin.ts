import type { ThemeMode } from '@/features/theme';

type Area = [x: number, y: number, width: number, height: number];

interface Tone {
  fill: string;
  border: string;
}

type Palette = Record<'front' | 'side' | 'top', Tone>;

const PALETTES: Record<ThemeMode, Palette> = {
  dark: {
    front: { fill: '#6c6c6c', border: '#5e5e5e' },
    side: { fill: '#787878', border: '#696969' },
    top: { fill: '#484848', border: '#3f3f3f' },
  },
  light: {
    front: { fill: '#b8b8b8', border: '#a6a6a6' },
    side: { fill: '#c6c6c6', border: '#b4b4b4' },
    top: { fill: '#9a9a9a', border: '#8c8c8c' },
  },
};

const PARTS = [
  [0, 0, 8, 8, 8],
  [16, 16, 8, 12, 4],
  [40, 16, 4, 12, 4],
  [32, 48, 4, 12, 4],
  [0, 16, 4, 12, 4],
  [16, 48, 4, 12, 4],
];

function facesOf(
  [x, y, width, height, depth]: number[],
  { front, side, top }: Palette,
) {
  const row = y + depth;
  const faces: [Tone, Area][] = [
    [top, [x + depth, y, width, depth]],
    [top, [x + depth + width, y, width, depth]],
    [side, [x, row, depth, height]],
    [front, [x + depth, row, width, height]],
    [side, [x + depth + width, row, depth, height]],
    [front, [x + 2 * depth + width, row, width, height]],
  ];
  return faces;
}

export function drawBlankSkin(mode: ThemeMode): string {
  const canvas = document.createElement('canvas');
  canvas.width = 64;
  canvas.height = 64;
  const context = canvas.getContext('2d');
  if (!context) return canvas.toDataURL();

  for (const [{ fill, border }, area] of PARTS.flatMap((part) =>
    facesOf(part, PALETTES[mode]),
  )) {
    const [x, y, width, height] = area;
    context.fillStyle = border;
    context.fillRect(...area);
    context.fillStyle = fill;
    context.fillRect(x + 1, y + 1, width - 2, height - 2);
  }
  return canvas.toDataURL();
}
