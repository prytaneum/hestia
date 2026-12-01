// The author example of the plugin UI plan, kept here so `tsc` holds it against the generated API.
import { definePlugin, Page, Table, t } from '@hestia/ui';
import { onServerChanged } from '@hestia/ui/api/servers/on-server-changed';
import { start } from '@hestia/ui/api/servers/server-control';
import { list, type Server } from '@hestia/ui/api/servers/server-read';
import { useEffect, useState } from 'react';

function Servers() {
  const [servers, setServers] = useState<Server[]>([]);
  useEffect(() => {
    list().then(setServers);
    return onServerChanged(() => list().then(setServers));
  }, []);
  return (
    <Page title={t('page.servers.title')}>
      <Table
        label={t('page.servers.table')}
        rows={servers}
        rowKey="id"
        columns={[
          { key: 'name' },
          { key: 'flavor' },
          { key: 'gameVersion' },
          { key: 'running' },
        ]}
        rowActions={[{ id: 'start', label: t('action.start') }]}
        onRowAction={({ action, key }) => {
          if (action === 'start') start(key);
        }}
      />
    </Page>
  );
}

export default definePlugin({ pages: { servers: Servers } });
