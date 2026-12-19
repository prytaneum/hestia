import { registerInstance } from './contributions/instance';
import { registerLiveSync } from './contributions/live-sync';
import { registerNav } from './contributions/nav';
import { registerSettings } from './contributions/settings';

export function registerBuiltins() {
  registerNav();
  registerSettings();
  registerInstance();
  registerLiveSync();
}
