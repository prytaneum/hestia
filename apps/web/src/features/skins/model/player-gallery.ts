import { logError } from '@/lib/errors';

import { type Figure, restingAngle } from './figure';
import { PlayerFigure } from './player-figure';
import { PlayerView } from './player-view';

interface Tile {
  look: Figure;
  element: HTMLElement;
  figure: PlayerFigure;
  dressed: boolean;
}

export class PlayerGallery extends PlayerView {
  private readonly tiles = new Map<string, Tile>();

  show(looks: Figure[], elements: Map<string, HTMLElement>): void {
    for (const [id, { figure }] of this.tiles) {
      if (elements.has(id)) continue;
      figure.dispose();
      this.tiles.delete(id);
    }
    for (const look of looks) {
      const element = elements.get(look.id);
      if (!element) continue;
      const figure = this.tiles.get(look.id)?.figure ?? this.createFigure(look);
      this.tiles.set(look.id, { look, element, figure, dressed: false });
    }
  }

  override dispose(): void {
    for (const { figure } of this.tiles.values()) figure.dispose();
    this.tiles.clear();
    super.dispose();
  }

  private createFigure(look: Figure): PlayerFigure {
    const figure = new PlayerFigure();
    figure.target.angle = restingAngle(look.facing);
    figure.snap();
    figure.group.visible = false;
    this.studio.scene.add(figure.group);
    return figure;
  }

  protected draw(delta: number): void {
    this.renderer.setScissorTest(false);
    this.renderer.clear();
    this.renderer.setScissorTest(true);
    const bounds = this.canvas.getBoundingClientRect();
    for (const tile of this.tiles.values()) this.drawTile(tile, bounds, delta);
  }

  private drawTile(tile: Tile, bounds: DOMRect, delta: number): void {
    const { look, element, figure } = tile;
    const area = element.getBoundingClientRect();
    if (area.bottom < bounds.top || area.top > bounds.bottom) return;

    if (!tile.dressed) {
      tile.dressed = true;
      figure.wear(look, this.animated).catch(logError);
    }
    figure.update(delta, this.animated);

    const x = area.left - bounds.left;
    const y = bounds.bottom - area.bottom;
    this.renderer.setViewport(x, y, area.width, area.height);
    this.renderer.setScissor(x, y, area.width, area.height);
    this.camera.aspect = area.width / area.height;
    this.camera.updateProjectionMatrix();
    figure.group.visible = true;
    this.renderer.render(this.studio.scene, this.camera);
    figure.group.visible = false;
  }
}
