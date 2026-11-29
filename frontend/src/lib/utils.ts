import { type ClassValue, clsx } from 'clsx';
import { twMerge } from 'tailwind-merge';

export function cn(...inputs: ClassValue[]) {
  return twMerge(clsx(inputs));
}

export function slots(count: number): number[] {
  return Array.from({ length: count }, (_, slot) => slot);
}
