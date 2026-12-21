import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';

import { screenshotsApi } from '@/api/screenshots';
import { notify } from '@/lib/notify';
import { m } from '@/paraglide/messages.js';

import { screenshotsKey, screenshotsQuery } from './options';

export function useScreenshots(instanceId?: string) {
  return useQuery(screenshotsQuery(instanceId));
}

export function useScreenshotCount(instanceId: string) {
  return useScreenshots(instanceId).data?.length;
}

export function useRemoveScreenshot() {
  const queryClient = useQueryClient();
  return useMutation({
    meta: { inlineError: true },
    mutationFn: screenshotsApi.remove,
    onSuccess: () =>
      notify({
        level: 'success',
        title: m['app.screenshots.notice.removed'](),
      }),
    onSettled: () =>
      queryClient.invalidateQueries({ queryKey: screenshotsKey }),
  });
}

export function useCopyScreenshot() {
  return useMutation({
    mutationFn: screenshotsApi.copy,
    onSuccess: () =>
      notify({
        level: 'success',
        title: m['app.screenshots.notice.copied'](),
      }),
  });
}

export function useRevealScreenshot() {
  return useMutation({ mutationFn: screenshotsApi.reveal });
}
