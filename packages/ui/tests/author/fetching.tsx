import { definePlugin, fetch } from '@hestia/ui';

export default definePlugin({
  actions: {
    load: async () => {
      await fetch('https://api.example/status');
    },
  },
});
