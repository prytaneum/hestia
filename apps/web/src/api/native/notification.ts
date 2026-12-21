import {
  isPermissionGranted,
  requestPermission,
  sendNotification,
} from '@tauri-apps/plugin-notification';

let permission: Promise<boolean> | undefined;

function allowed(): Promise<boolean> {
  permission ??= isPermissionGranted().then(
    async (granted) => granted || (await requestPermission()) === 'granted',
  );
  return permission;
}

export const notificationApi = {
  send: async (title: string, body?: string) => {
    if (await allowed()) sendNotification({ title, body });
  },
};
