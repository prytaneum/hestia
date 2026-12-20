import {
  type AnimationClip,
  Box3,
  DoubleSide,
  Mesh,
  MeshStandardMaterial,
  type MeshStandardMaterialParameters,
  NearestFilter,
  type Object3D,
  ShaderChunk,
  SRGBColorSpace,
  type Texture,
  TextureLoader,
  Vector3,
} from 'three';
import { type GLTF, GLTFLoader } from 'three/addons/loaders/GLTFLoader.js';

import type { SkinVariant } from '@/api/skins';

export interface PlayerLook {
  variant: SkinVariant;
  texture: string;
  cape?: string;
}

export interface Player {
  object: Object3D;
  clips: AnimationClip[];
  dispose: () => void;
}

const PART_SCALES: [prefix: string, scale: number][] = [
  ['Body', 1.016],
  ['Right_Arm', 1.008],
  ['Left_Arm', 1.008],
  ['Left_Leg', 0.992],
];

const models = new Map<SkinVariant, Promise<GLTF>>();

function loadModel(variant: SkinVariant): Promise<GLTF> {
  const cached = models.get(variant);
  if (cached) return cached;
  const model = new GLTFLoader()
    .loadAsync(`/models/${variant}-player.gltf`)
    .then(separateParts);
  models.set(variant, model);
  model.catch(() => models.delete(variant));
  return model;
}

function separateParts(model: GLTF): GLTF {
  model.scene.traverse((child) => {
    if (!(child instanceof Mesh)) return;
    const part = PART_SCALES.find(([prefix]) => child.name.startsWith(prefix));
    if (!part) return;
    const center = new Box3()
      .setFromBufferAttribute(child.geometry.attributes.position)
      .getCenter(new Vector3());
    child.geometry
      .translate(-center.x, -center.y, -center.z)
      .scale(part[1], part[1], part[1])
      .translate(center.x, center.y, center.z);
  });
  return model;
}

async function loadTexture(url: string): Promise<Texture> {
  const texture = await new TextureLoader().loadAsync(url);
  texture.colorSpace = SRGBColorSpace;
  texture.flipY = false;
  texture.magFilter = NearestFilter;
  texture.minFilter = NearestFilter;
  return texture;
}

function skinMaterial(
  parameters: MeshStandardMaterialParameters,
): MeshStandardMaterial {
  const material = new MeshStandardMaterial({
    alphaTest: 0.1,
    flatShading: true,
    roughness: 1,
    ...parameters,
  });
  material.onBeforeCompile = (shader) => {
    shader.vertexShader = sampleInsideFaces(shader.vertexShader, 'vertex');
    shader.fragmentShader = sampleInsideFaces(
      shader.fragmentShader,
      'fragment',
    );
  };
  return material;
}

function sampleInsideFaces(source: string, stage: 'vertex' | 'fragment') {
  const chunk = `uv_pars_${stage}` as const;
  return source.replace(
    `#include <${chunk}>`,
    ShaderChunk[chunk].replace(
      'varying vec2 vMapUv;',
      'centroid varying vec2 vMapUv;',
    ),
  );
}

export async function loadPlayer(look: PlayerLook): Promise<Player> {
  const [model, skin, cape] = await Promise.all([
    loadModel(look.variant),
    loadTexture(look.texture),
    look.cape ? loadTexture(look.cape) : null,
  ]);

  const base = skinMaterial({ map: skin });
  const layer = skinMaterial({
    map: skin,
    transparent: true,
  });
  const back = skinMaterial({
    map: cape,
    side: DoubleSide,
  });

  const object = model.scene.clone(true);
  object.traverse((child) => {
    if (!(child instanceof Mesh)) return;
    child.castShadow = true;
    if (child.material.name === 'cape') {
      child.material = back;
      child.visible = cape !== null;
    } else {
      child.material = child.name.endsWith('_Layer') ? layer : base;
    }
  });

  return {
    object,
    clips: model.animations,
    dispose: () => {
      for (const item of [base, layer, back, skin, cape]) item?.dispose();
    },
  };
}
