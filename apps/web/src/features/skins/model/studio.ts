import {
  AmbientLight,
  Color,
  DirectionalLight,
  Fog,
  MathUtils,
  Mesh,
  PerspectiveCamera,
  PlaneGeometry,
  Scene,
  ShadowMaterial,
  SRGBColorSpace,
} from 'three';

const FLOOR_SIZE = 32;
const FOV = 20;
const VIEW_HEIGHT = 2.45;
const DISTANCE = VIEW_HEIGHT / (2 * Math.tan(MathUtils.degToRad(FOV / 2)));
const HAZE = { near: 7, far: 11.1 };

export class Studio {
  readonly scene = new Scene();
  private readonly haze = new Fog(0x000000, HAZE.near, HAZE.far);
  private readonly floor = new Mesh(
    new PlaneGeometry(FLOOR_SIZE, FLOOR_SIZE),
    new ShadowMaterial({ opacity: 0.35 }),
  );

  constructor() {
    const light = new DirectionalLight(0xffffff, 1.8);
    light.position.set(-2.5, 8, 4);
    light.castShadow = true;
    light.shadow.mapSize.set(2048, 2048);
    light.shadow.radius = 3;
    Object.assign(light.shadow.camera, {
      left: -7,
      right: 7,
      top: 7,
      bottom: -7,
    });

    this.floor.rotation.x = -Math.PI / 2;
    this.floor.receiveShadow = true;
    this.scene.fog = this.haze;
    this.scene.add(new AmbientLight(0xffffff, 2.2), light, this.floor);
    this.paint();
  }

  paint(): void {
    this.haze.color.copy(themeColor('--background'));
  }

  dispose(): void {
    this.floor.geometry.dispose();
    this.floor.material.dispose();
  }
}

export function createCamera(): PerspectiveCamera {
  const camera = new PerspectiveCamera(FOV, 1, 2, 20);
  camera.position.set(0, 1.5, DISTANCE);
  camera.lookAt(0, 1.05, 0);
  return camera;
}

function themeColor(token: string): Color {
  const canvas = document.createElement('canvas');
  canvas.width = 1;
  canvas.height = 1;
  const context = canvas.getContext('2d');
  if (!context) return new Color();
  context.fillStyle = getComputedStyle(
    document.documentElement,
  ).getPropertyValue(token);
  context.fillRect(0, 0, 1, 1);
  const [red, green, blue] = context.getImageData(0, 0, 1, 1).data;
  return new Color().setRGB(red / 255, green / 255, blue / 255, SRGBColorSpace);
}
