import { Raycaster, Vector2 } from 'three';

import { type Facing, type Figure, restingAngle } from './figure';
import { PlayerFigure } from './player-figure';
import { PlayerView } from './player-view';

export interface Inset {
  top: number;
  bottom: number;
}

const VISIBLE_REACH = 2;
const LOADED_REACH = VISIBLE_REACH + 1;
const RADIANS_PER_PIXEL = 0.01;
const CLICK_PIXELS = 4;
const WHEEL_PAUSE_MS = 140;

export class PlayerStage extends PlayerView {
  onPick: (id: string) => void = () => undefined;
  onStep: (by: number) => void = () => undefined;
  private readonly figures = new Map<string, PlayerFigure>();
  private readonly listeners = new AbortController();
  private selected = '';

  constructor(
    canvas: HTMLCanvasElement,
    private readonly inset: Inset,
  ) {
    super(canvas);
    this.renderer.shadowMap.enabled = true;
    this.listen();
  }

  async show(looks: Figure[], selected: string): Promise<void> {
    const center = looks.findIndex((look) => look.id === selected);
    const placed = looks
      .map((look, index) => ({
        look,
        offset: wrap(index - center, looks.length),
      }))
      .filter(({ offset }) => Math.abs(offset) <= LOADED_REACH);

    const ids = new Set(placed.map(({ look }) => look.id));
    for (const [id, figure] of this.figures) {
      if (ids.has(id)) continue;
      figure.dispose();
      this.figures.delete(id);
    }

    const changed = this.selected !== selected;
    this.selected = selected;
    await Promise.all(
      placed.map(({ look, offset }) => {
        const known = this.figures.get(look.id);
        const figure = known ?? new PlayerFigure();
        const jumped = Math.abs(offset - figure.offset) > looks.length / 2;
        figure.offset = offset;
        place(figure, offset);
        if (offset !== 0 || changed) {
          figure.target.angle = restingAngle(look.facing, offset);
        }
        if (!known || jumped) figure.snap();
        if (!known) {
          this.figures.set(look.id, figure);
          this.studio.scene.add(figure.group);
        }
        return figure.wear(look, this.animated);
      }),
    );
  }

  repaint(): void {
    this.studio.paint();
  }

  face(facing: Facing): void {
    const figure = this.figures.get(this.selected);
    if (figure) figure.target.angle = restingAngle(facing);
  }

  override dispose(): void {
    this.listeners.abort();
    for (const figure of this.figures.values()) figure.dispose();
    this.figures.clear();
    super.dispose();
  }

  protected draw(delta: number): void {
    for (const figure of this.figures.values()) {
      figure.update(delta, this.animated);
    }
    this.renderer.render(this.studio.scene, this.camera);
  }

  protected override resize(): void {
    super.resize();
    const { clientWidth, clientHeight } = this.canvas;
    const height = clientHeight - this.inset.top - this.inset.bottom;
    this.camera.aspect = clientWidth / height;
    this.camera.setViewOffset(
      clientWidth,
      height,
      0,
      -this.inset.top,
      clientWidth,
      clientHeight,
    );
  }

  private listen(): void {
    const { signal } = this.listeners;
    let start = 0;
    let last: number | null = null;
    let lastWheel = 0;

    this.canvas.addEventListener(
      'pointerdown',
      (event) => {
        this.canvas.setPointerCapture(event.pointerId);
        start = event.clientX;
        last = event.clientX;
      },
      { signal },
    );
    this.canvas.addEventListener(
      'pointermove',
      (event) => {
        const figure = this.figures.get(this.selected);
        if (last === null || !figure) return;
        figure.target.angle += (event.clientX - last) * RADIANS_PER_PIXEL;
        last = event.clientX;
      },
      { signal },
    );
    this.canvas.addEventListener(
      'pointerup',
      (event) => {
        if (Math.abs(event.clientX - start) < CLICK_PIXELS) this.pick(event);
      },
      { signal },
    );
    this.canvas.addEventListener(
      'wheel',
      ({ deltaX, deltaY, timeStamp }) => {
        const by = Math.sign(deltaY || deltaX);
        if (by === 0 || timeStamp - lastWheel < WHEEL_PAUSE_MS) return;
        lastWheel = timeStamp;
        this.onStep(by);
      },
      { signal, passive: true },
    );
    this.canvas.addEventListener(
      'lostpointercapture',
      () => {
        last = null;
      },
      { signal },
    );
  }

  private pick({ offsetX, offsetY }: PointerEvent): void {
    const point = new Vector2(
      (offsetX / this.canvas.clientWidth) * 2 - 1,
      1 - (offsetY / this.canvas.clientHeight) * 2,
    );
    const ray = new Raycaster();
    ray.setFromCamera(point, this.camera);
    const hits = [...this.figures].flatMap(([id, { group, offset }]) =>
      Math.abs(offset) > VISIBLE_REACH
        ? []
        : ray
            .intersectObject(group)
            .slice(0, 1)
            .map(({ distance }) => ({ id, distance })),
    );
    const [nearest] = hits.sort((a, b) => a.distance - b.distance);
    if (nearest) this.onPick(nearest.id);
  }
}

function wrap(offset: number, length: number): number {
  const half = Math.floor((length - 1) / 2);
  return ((offset + half + length) % length) - half;
}

function place(figure: PlayerFigure, offset: number): void {
  const steps = Math.abs(offset);
  const x = steps === 0 ? 0 : 1.25 + (steps - 1) * 1.05;
  figure.target.position.set(Math.sign(offset) * x, 0, -1.5 * steps);
}
