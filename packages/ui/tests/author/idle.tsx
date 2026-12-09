import { definePlugin, fetch } from '@hestia/ui';
import { list } from '@hestia/ui/api/servers/server-read';

const never = () => fetch('https://api.example/status');
export type Never = typeof never;

const unused = () => list();
export type Unused = typeof unused;

export default definePlugin({ actions: { load: async () => {} } });
