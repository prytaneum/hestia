import { definePlugin, fetch } from '@hestia/ui';

const never = () => fetch('https://api.example/status');
export type Never = typeof never;

export default definePlugin({ actions: { load: async () => {} } });
