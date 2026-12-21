import { toast } from 'sonner';

import { notificationApi } from '@/api/native/notification';

import { logger } from './logger';

export type NoticeLevel = 'success' | 'info' | 'warning' | 'error';

export interface Notice {
  title: string;
  body?: string;
  level: NoticeLevel;
  action?: { label: string; onClick: () => void };
  onlyIfAway?: boolean;
}

const log = logger.child({ scope: 'notify' });

export function notify({ title, body, level, action, onlyIfAway }: Notice) {
  const away = !document.hasFocus();
  if (!onlyIfAway) toast[level](title, { description: body, action });
  if (away) {
    notificationApi
      .send(title, body)
      .catch((err) => log.debug({ err }, 'os notification failed'));
  }
}
