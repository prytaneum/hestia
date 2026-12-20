import { AnimationMixer, Group, MathUtils, Vector3 } from 'three';

import { loadPlayer, type Player, type PlayerLook } from './player-model';

const SPEED = 9;

export class PlayerFigure {
  readonly group = new Group();
  readonly target = { position: new Vector3(), angle: 0 };
  offset = 0;
  private look = '';
  private player: Player | undefined;
  private mixer: AnimationMixer | undefined;

  async wear(look: PlayerLook, animated: boolean): Promise<void> {
    const id = [look.variant, look.texture, look.cape].join();
    if (id === this.look) return;
    this.look = id;
    const player = await loadPlayer(look).catch((error) => {
      if (id === this.look) this.look = '';
      throw error;
    });
    if (id !== this.look) return player.dispose();

    const time = this.mixer?.time ?? Math.random() * 4;
    this.undress();
    this.player = player;
    this.mixer = new AnimationMixer(player.object);
    const idle = player.clips.find((clip) => clip.name === 'idle');
    if (idle) this.mixer.clipAction(idle).play();
    this.mixer.update(animated ? time : 0);
    this.group.add(player.object);
  }

  update(delta: number, animated: boolean): void {
    const { position, rotation } = this.group;
    if (!animated) {
      this.snap();
      return;
    }
    this.mixer?.update(delta);
    position.lerp(this.target.position, 1 - Math.exp(-SPEED * delta));
    rotation.y = MathUtils.damp(rotation.y, this.target.angle, SPEED, delta);
  }

  snap(): void {
    this.group.position.copy(this.target.position);
    this.group.rotation.y = this.target.angle;
  }

  dispose(): void {
    this.look = '';
    this.undress();
    this.group.removeFromParent();
  }

  private undress(): void {
    if (!this.player) return;
    this.player.object.removeFromParent();
    this.player.dispose();
  }
}
