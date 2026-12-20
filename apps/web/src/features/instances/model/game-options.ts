import { m } from '@/paraglide/messages.js';

export const OPTION_CATEGORIES = [
  'video',
  'sound',
  'controls',
  'keys',
  'chat',
  'accessibility',
  'general',
  'other',
] as const;

export type OptionCategory = (typeof OPTION_CATEGORIES)[number];

export type SliderFormat =
  | 'percent'
  | 'degrees'
  | 'number'
  | 'chunks'
  | 'fps'
  | 'seconds'
  | 'gui_scale';

export interface SliderControl {
  kind: 'slider';
  min: number;
  max: number;
  step: number;
  format: SliderFormat;
}

export interface SelectControl {
  kind: 'select';
  choices: Record<string, ChoiceLabel>;
}

export type OptionControl =
  | { kind: 'toggle' | 'key' | 'language' | 'text' }
  | SliderControl
  | SelectControl;

type ChoiceLabel =
  | 'off'
  | 'all'
  | 'decreased'
  | 'minimal'
  | 'fast'
  | 'fancy'
  | 'fabulous'
  | 'custom'
  | 'afk'
  | 'minimized'
  | 'threaded'
  | 'partly_blocking'
  | 'blocking'
  | 'crosshair'
  | 'hotbar'
  | 'rgss'
  | 'anisotropic'
  | 'x2'
  | 'x4'
  | 'x8'
  | 'default'
  | 'opengl'
  | 'vulkan'
  | 'never'
  | 'pause'
  | 'pause_and_toast'
  | 'constant'
  | 'frequent'
  | 'shown'
  | 'commands_only'
  | 'hidden'
  | 'chat'
  | 'system'
  | 'left'
  | 'right'
  | 'limited'
  | 'none';

const toggle: OptionControl = { kind: 'toggle' };
const key: OptionControl = { kind: 'key' };

const slider = (
  min: number,
  max: number,
  step: number,
  format: SliderFormat,
): OptionControl => ({ kind: 'slider', min, max, step, format });

const select = (choices: Record<string, ChoiceLabel>): OptionControl => ({
  kind: 'select',
  choices,
});

const percent = slider(0, 1, 0.01, 'percent');

const CATALOG = {
  video: {
    fov: slider(30, 110, 1, 'degrees'),
    graphicsPreset: select({
      fast: 'fast',
      fancy: 'fancy',
      fabulous: 'fabulous',
      custom: 'custom',
    }),
    ao: toggle,
    gamma: percent,
    guiScale: slider(0, 8, 1, 'gui_scale'),
    renderDistance: slider(2, 32, 1, 'chunks'),
    simulationDistance: slider(5, 32, 1, 'chunks'),
    entityDistanceScaling: slider(0.5, 5, 0.25, 'percent'),
    maxFps: slider(10, 260, 10, 'fps'),
    inactivityFpsLimit: select({ afk: 'afk', minimized: 'minimized' }),
    enableVsync: toggle,
    fullscreen: toggle,
    exclusiveFullscreen: toggle,
    bobView: toggle,
    attackIndicator: select({ 0: 'off', 1: 'crosshair', 2: 'hotbar' }),
    particles: select({ 0: 'all', 1: 'decreased', 2: 'minimal' }),
    renderClouds: select({ false: 'off', fast: 'fast', true: 'fancy' }),
    cloudRange: slider(2, 128, 1, 'chunks'),
    weatherRadius: slider(3, 10, 1, 'number'),
    entityShadows: toggle,
    vignette: toggle,
    cutoutLeaves: toggle,
    improvedTransparency: toggle,
    mipmapLevels: slider(0, 4, 1, 'number'),
    textureFiltering: select({ 0: 'none', 1: 'rgss', 2: 'anisotropic' }),
    maxAnisotropyBit: select({ 1: 'x2', 2: 'x4', 3: 'x8' }),
    biomeBlendRadius: slider(0, 7, 1, 'number'),
    prioritizeChunkUpdates: select({
      0: 'threaded',
      1: 'partly_blocking',
      2: 'blocking',
    }),
    chunkSectionFadeInTime: slider(0, 2, 0.05, 'seconds'),
    preferredGraphicsBackend: select({
      default: 'default',
      opengl: 'opengl',
      vulkan: 'vulkan',
    }),
  },
  sound: {
    soundCategory_master: percent,
    soundCategory_music: percent,
    soundCategory_record: percent,
    soundCategory_weather: percent,
    soundCategory_block: percent,
    soundCategory_hostile: percent,
    soundCategory_neutral: percent,
    soundCategory_player: percent,
    soundCategory_ambient: percent,
    soundCategory_voice: percent,
    soundCategory_ui: percent,
    musicFrequency: select({
      DEFAULT: 'default',
      FREQUENT: 'frequent',
      CONSTANT: 'constant',
    }),
    musicToast: select({
      never: 'never',
      pause: 'pause',
      pause_and_toast: 'pause_and_toast',
    }),
    directionalAudio: toggle,
  },
  controls: {
    mouseSensitivity: slider(0, 1, 0.005, 'percent'),
    mouseWheelSensitivity: slider(0.1, 10, 0.1, 'number'),
    invertYMouse: toggle,
    invertXMouse: toggle,
    discrete_mouse_scroll: toggle,
    rawMouseInput: toggle,
    touchscreen: toggle,
    autoJump: toggle,
    toggleCrouch: toggle,
    toggleSprint: toggle,
    toggleAttack: toggle,
    toggleUse: toggle,
    sprintWindow: slider(0, 10, 1, 'number'),
    allowCursorChanges: toggle,
    operatorItemsTab: toggle,
  },
  keys: {
    'key_key.forward': key,
    'key_key.left': key,
    'key_key.back': key,
    'key_key.right': key,
    'key_key.jump': key,
    'key_key.sneak': key,
    'key_key.sprint': key,
    'key_key.attack': key,
    'key_key.use': key,
    'key_key.pickItem': key,
    'key_key.inventory': key,
    'key_key.drop': key,
    'key_key.swapOffhand': key,
    'key_key.chat': key,
    'key_key.command': key,
    'key_key.playerlist': key,
    'key_key.socialInteractions': key,
    'key_key.friends': key,
    'key_key.advancements': key,
    'key_key.quickActions': key,
    'key_key.screenshot': key,
    'key_key.togglePerspective': key,
    'key_key.smoothCamera': key,
    'key_key.fullscreen': key,
    'key_key.toggleGui': key,
    'key_key.spectatorOutlines': key,
    'key_key.spectatorHotbar': key,
    'key_key.saveToolbarActivator': key,
    'key_key.loadToolbarActivator': key,
    'key_key.hotbar.1': key,
    'key_key.hotbar.2': key,
    'key_key.hotbar.3': key,
    'key_key.hotbar.4': key,
    'key_key.hotbar.5': key,
    'key_key.hotbar.6': key,
    'key_key.hotbar.7': key,
    'key_key.hotbar.8': key,
    'key_key.hotbar.9': key,
  },
  chat: {
    chatVisibility: select({ 0: 'shown', 1: 'commands_only', 2: 'hidden' }),
    chatColors: toggle,
    chatLinks: toggle,
    chatLinksPrompt: toggle,
    chatOpacity: percent,
    textBackgroundOpacity: percent,
    backgroundForChatOnly: toggle,
    chatScale: percent,
    chatWidth: percent,
    chatHeightFocused: percent,
    chatHeightUnfocused: percent,
    chatLineSpacing: percent,
    chatDelay: slider(0, 6, 0.1, 'seconds'),
    autoSuggestions: toggle,
    hideMatchedNames: toggle,
    saveChatDrafts: toggle,
    onlyShowSecureChat: toggle,
  },
  accessibility: {
    narrator: select({ 0: 'off', 1: 'all', 2: 'chat', 3: 'system' }),
    narratorHotkey: toggle,
    showSubtitles: toggle,
    highContrast: toggle,
    highContrastBlockOutline: toggle,
    menuBackgroundBlurriness: slider(0, 10, 1, 'number'),
    notificationDisplayTime: slider(0.5, 10, 0.5, 'percent'),
    fovEffectScale: percent,
    screenEffectScale: percent,
    darknessEffectScale: percent,
    damageTiltStrength: percent,
    glintSpeed: percent,
    glintStrength: percent,
    panoramaScrollSpeed: percent,
    hideLightningFlashes: toggle,
    hideSplashTexts: toggle,
    darkMojangStudiosBackground: toggle,
    rotateWithMinecart: toggle,
  },
  general: {
    lang: { kind: 'language' },
    forceUnicodeFont: toggle,
    japaneseGlyphVariants: toggle,
    mainHand: select({ left: 'left', right: 'right' }),
    modelPart_cape: toggle,
    modelPart_hat: toggle,
    modelPart_jacket: toggle,
    modelPart_left_sleeve: toggle,
    modelPart_right_sleeve: toggle,
    modelPart_left_pants_leg: toggle,
    modelPart_right_pants_leg: toggle,
    pauseOnLostFocus: toggle,
    advancedItemTooltips: toggle,
    reducedDebugInfo: toggle,
    showAutosaveIndicator: toggle,
    hideServerAddress: toggle,
    allowServerListing: toggle,
    realmsNotifications: toggle,
    inGameNotification: toggle,
    sharePresence: select({ all: 'all', limited: 'limited', none: 'none' }),
    skipMultiplayerWarning: toggle,
    telemetryOptInExtra: toggle,
  },
} as const satisfies Partial<
  Record<OptionCategory, Record<string, OptionControl>>
>;

type Catalog = typeof CATALOG;
type Known = { [C in keyof Catalog]: keyof Catalog[C] }[keyof Catalog];
type KnownBind = Extract<Known, `key_key.${string}`>;
type BindName<K> = K extends `key_key.${infer Name}` ? Name : never;
type KnownSetting = Exclude<Known, KnownBind>;

export interface GameOption {
  key: string;
  category: OptionCategory;
  control: OptionControl;
  label: string;
  order: number;
}

const KEY_BIND = 'key_';
const DEBUG_BIND = 'key_key.debug.';

const known = new Map(
  Object.entries(CATALOG).flatMap(([category, options]) =>
    Object.entries(options).map(([name, control]) => [
      name,
      {
        category: category as OptionCategory,
        control: control as OptionControl,
      },
    ]),
  ),
);
const order = new Map([...known.keys()].map((name, index) => [name, index]));

export function gameOption(name: string, value: string): GameOption {
  const option = known.get(name);
  if (option) {
    return {
      ...option,
      key: name,
      label: knownLabel(name),
      order: order.get(name) ?? 0,
    };
  }
  return {
    key: name,
    category: 'other',
    control: guessControl(name, value),
    label: name.startsWith(KEY_BIND) ? name.slice(KEY_BIND.length) : name,
    order: known.size + (name.startsWith(DEBUG_BIND) ? 1 : 0),
  };
}

function knownLabel(name: string) {
  return name.startsWith(KEY_BIND)
    ? m[
        `app.instances.sync.bind.${name.slice('key_key.'.length) as BindName<KnownBind>}`
      ]()
    : m[`app.instances.sync.option.${name as KnownSetting}`]();
}

function guessControl(name: string, value: string): OptionControl {
  if (name.startsWith(KEY_BIND)) return key;
  return value === 'true' || value === 'false' ? toggle : { kind: 'text' };
}
