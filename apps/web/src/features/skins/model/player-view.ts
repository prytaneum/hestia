import { WebGLRenderer } from 'three';

import { createCamera, Studio } from './studio';

export abstract class PlayerView {
  protected readonly renderer: WebGLRenderer;
  protected readonly studio = new Studio();
  protected readonly camera = createCamera();
  protected readonly animated = !window.matchMedia(
    '(prefers-reduced-motion: reduce)',
  ).matches;
  private readonly resizes = new ResizeObserver(() => this.resize());
  private lastFrame = 0;

  constructor(protected readonly canvas: HTMLCanvasElement) {
    this.renderer = new WebGLRenderer({ canvas, antialias: true, alpha: true });
    this.renderer.setPixelRatio(Math.min(window.devicePixelRatio, 2));
    this.renderer.setAnimationLoop(this.loop);
    this.resizes.observe(canvas);
  }

  pause(paused: boolean): void {
    this.renderer.setAnimationLoop(paused ? null : this.loop);
  }

  dispose(): void {
    this.resizes.disconnect();
    this.renderer.setAnimationLoop(null);
    this.studio.dispose();
    this.renderer.dispose();
  }

  protected abstract draw(delta: number): void;

  protected resize(): void {
    const { clientWidth, clientHeight } = this.canvas;
    this.renderer.setSize(clientWidth, clientHeight, false);
  }

  private readonly loop = (time: number) => {
    const delta = Math.min((time - this.lastFrame) / 1000, 0.1);
    this.lastFrame = time;
    this.draw(delta);
  };
}
