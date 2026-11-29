// Generated from the WIT by scripts/gen-wire.sh. Do not edit.

export type Color = 'red' | 'dark-blue';

export interface Point {
  x: number;
  y: number;
}

export interface Sample {
  small: number;
  wide: bigint;
  signed: bigint;
  negative: number;
  ratio: number;
  letter: string;
  flag: boolean;
  payload: Uint8Array;
  maybe: string | null;
  maybeWide: bigint | null;
  pair: [string, number];
  color: Color;
  shape: Shape;
  shapes: Array<Shape>;
  outcome: { tag: 'ok'; val: bigint } | { tag: 'err'; val: string };
  done: { tag: 'ok' } | { tag: 'err'; val: string };
  noError: { tag: 'ok'; val: string } | { tag: 'err' };
}

export type Shape =
  | { tag: 'empty' }
  | { tag: 'circle'; val: Point }
  | { tag: 'label'; val: string }
  | { tag: 'outline'; val: Array<Point> }
  | { tag: 'pair'; val: [bigint, string] };
