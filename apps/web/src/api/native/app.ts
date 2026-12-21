import { getVersion } from '@tauri-apps/api/app';

export const appApi = {
  version: getVersion,
};
