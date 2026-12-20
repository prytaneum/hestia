import { registerActivity } from './contributions/activity';
import { registerInstance } from './contributions/instance';
import { registerLiveSync } from './contributions/live-sync';
import { registerNav } from './contributions/nav';
import { registerSettings } from './contributions/settings';
import { registerSkins } from './contributions/skins';
import { registerThemes } from './contributions/theme';

export function registerBuiltins() {
  registerNav();
  registerSettings();
  registerInstance();
  registerLiveSync();
  registerThemes();
  registerActivity();
  registerSkins();
}
