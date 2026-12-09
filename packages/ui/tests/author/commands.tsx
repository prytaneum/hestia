import {
  Button,
  definePlugin,
  Empty,
  HestiaError,
  run,
  Section,
  Text,
  t,
  useContext,
  useRequest,
} from '@hestia/ui';
import { useState } from 'react';

interface Usage {
  worlds: number;
}

function Disk() {
  const { entry } = useContext();
  const request = useRequest();
  const [usage, setUsage] = useState<Usage | null>(null);
  const [failure, setFailure] = useState<string | null>(null);

  const measure = () =>
    request<Usage>('usage').then(setUsage, (error: unknown) =>
      setFailure(error instanceof HestiaError ? error.tag : 'failed'),
    );

  return (
    <Section title={t('disk.title')}>
      {usage === null ? (
        <Empty title={failure ?? t('disk.unmeasured')} />
      ) : (
        <Text>{t('disk.worlds', { count: usage.worlds })}</Text>
      )}
      <Button label={t('disk.measure')} onPress={measure} />
      <Button
        label={t('disk.prune')}
        variant="danger"
        confirm={{ title: t('disk.prune.confirm') }}
        onPress={() => run('prune', { server: entry?.id })}
      />
    </Section>
  );
}

export default definePlugin({ pages: { disk: Disk } });
