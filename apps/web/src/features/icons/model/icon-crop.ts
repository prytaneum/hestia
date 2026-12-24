import type { AppError } from '@/api/core/error';
import type { IconChoice } from '@/api/instance';

export const MAX_ZOOM = 4;

export const OUTPUT_SIZE = 512;
const PIXEL_ART_SIZE = 128;
export const invalidIcon: AppError = { code: 'instance.invalid_icon' };

export interface IconCrop {
  src: string;
  ratio: number;
  zoom: number;
  x: number;
  y: number;
}

export function newCrop(src: string, ratio = 1): IconCrop {
  return { src, ratio, zoom: 1, x: 0.5, y: 0.5 };
}

export async function openCrop(src: string): Promise<IconCrop> {
  const { naturalWidth, naturalHeight } = await decode(src);
  return newCrop(src, naturalWidth / naturalHeight);
}

export function panCrop(crop: IconCrop, dx: number, dy: number): IconCrop {
  const { width, height } = extent(crop);
  return {
    ...crop,
    x: width > 1 ? clamp(crop.x - dx / (width - 1), 0, 1) : crop.x,
    y: height > 1 ? clamp(crop.y - dy / (height - 1), 0, 1) : crop.y,
  };
}

export function zoomCrop(crop: IconCrop, zoom: number): IconCrop {
  const next = { ...crop, zoom: clamp(zoom, 1, MAX_ZOOM) };
  const from = extent(crop);
  const to = extent(next);
  return {
    ...next,
    x: recenter(crop.x, from.width, to.width),
    y: recenter(crop.y, from.height, to.height),
  };
}

export function cropStyle(crop: IconCrop) {
  const { width, height } = extent(crop);
  return {
    width: `${width * 100}%`,
    height: `${height * 100}%`,
    left: `${(1 - width) * crop.x * 100}%`,
    top: `${(1 - height) * crop.y * 100}%`,
  };
}

export async function renderCrop(crop: IconCrop): Promise<IconChoice> {
  const image = await decode(crop.src);
  const { naturalWidth, naturalHeight } = image;
  const side = Math.min(naturalWidth, naturalHeight) / crop.zoom;
  const canvas = document.createElement('canvas');
  canvas.width = OUTPUT_SIZE;
  canvas.height = OUTPUT_SIZE;
  const context = canvas.getContext('2d');
  if (!context) throw invalidIcon;
  context.imageSmoothingEnabled = side > PIXEL_ART_SIZE;
  context.imageSmoothingQuality = 'high';
  context.drawImage(
    image,
    (naturalWidth - side) * crop.x,
    (naturalHeight - side) * crop.y,
    side,
    side,
    0,
    0,
    OUTPUT_SIZE,
    OUTPUT_SIZE,
  );
  return { kind: 'image', png: canvas.toDataURL('image/png') };
}

export async function decode(src: string): Promise<HTMLImageElement> {
  const image = new Image();
  image.src = src;
  await image.decode().catch(() => Promise.reject(invalidIcon));
  return image;
}

function extent({ ratio, zoom }: IconCrop) {
  return {
    width: zoom * Math.max(ratio, 1),
    height: zoom * Math.max(1 / ratio, 1),
  };
}

function recenter(offset: number, from: number, to: number) {
  if (to <= 1) return 0.5;
  const center = ((from - 1) * offset + 0.5) / from;
  return clamp((center * to - 0.5) / (to - 1), 0, 1);
}

function clamp(value: number, min: number, max: number) {
  return Math.min(Math.max(value, min), max);
}
