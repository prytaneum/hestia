import { definePlugin, fetch, Text, t } from '@hestia/ui';
import { notify } from '@hestia/ui/api/kernel/notify';
import { get } from '@hestia/ui/api/kernel/settings';
import { useEffect, useState } from 'react';

async function players(): Promise<number> {
  const server = (await get('server')) ?? 'play.example.com';
  const answer = await fetch(
    `https://status.example.com/v1/${encodeURIComponent(server)}`,
  );
  if (!answer.ok) throw new Error(`status ${answer.status}`);
  const { online } = (await answer.json()) as { online: number };
  return online;
}

function Online() {
  const [online, setOnline] = useState<number | null>(null);
  useEffect(() => {
    players().then(setOnline);
  }, []);
  return (
    <Text variant="heading">
      {online === null
        ? t('online.loading')
        : t('online.now', { count: online })}
    </Text>
  );
}

export default definePlugin({
  widgets: { online: Online },
  actions: {
    refresh: async () => {
      await notify('info', t('online.now', { count: await players() }));
    },
  },
});
