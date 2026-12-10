import { useLocation, useNavigate } from '@tanstack/react-router';
import { useEffect } from 'react';
import { notify } from '@/lib/notify';
import { blockedBy, type Owner } from '@/lib/plugin-owners';
import { m } from '@/paraglide/messages.js';
import { usePlugins } from '@/queries/plugin';

const NOTICE: Record<Owner, () => string> = {
  servers: m['plugin.disabled.notice.servers'],
  instances: m['plugin.disabled.notice.instances'],
  content: m['plugin.disabled.notice.content'],
};

export function OwnerGuard() {
  const { pathname } = useLocation();
  const navigate = useNavigate();
  const { list } = usePlugins();
  const blocked = blockedBy(pathname, list);

  useEffect(() => {
    if (!blocked) return;
    notify.info(NOTICE[blocked](), { id: `plugin-disabled:${blocked}` });
    void navigate({ to: '/', replace: true });
  }, [blocked, navigate]);

  return null;
}
