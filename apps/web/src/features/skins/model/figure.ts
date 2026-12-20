import type { PlayerLook } from './player-model';

export type Facing = 'front' | 'back';

export interface Figure extends PlayerLook {
  id: string;
  facing?: Facing;
}

const CENTER_ANGLE = -0.35;
const SIDE_ANGLE = -0.45;

export function restingAngle(facing: Facing = 'front', offset = 0): number {
  const turn = facing === 'back' ? Math.PI : 0;
  return turn + (offset === 0 ? CENTER_ANGLE : SIDE_ANGLE * Math.sign(offset));
}
