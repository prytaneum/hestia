import type { SkinVariant } from '@/api/skins';

const SLIM_GAP = [54, 20, 2, 12] as const;

export async function detectVariant(texture: string): Promise<SkinVariant> {
  const image = new Image();
  image.src = texture;
  await image.decode();
  const canvas = document.createElement('canvas');
  canvas.width = image.width;
  canvas.height = image.height;
  const context = canvas.getContext('2d');
  if (!context) return 'classic';
  context.drawImage(image, 0, 0);
  const { data } = context.getImageData(...SLIM_GAP);
  const empty = data.every((value, index) => index % 4 !== 3 || value === 0);
  return empty ? 'slim' : 'classic';
}
