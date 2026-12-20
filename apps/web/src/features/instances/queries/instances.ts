import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';

import {
  type Instance,
  type InstanceUpdate,
  instanceApi,
  type NewInstance,
} from '@/api/instance';
import { notify } from '@/lib/notify';
import { m } from '@/paraglide/messages.js';

import { isNotFound } from '../model/errors';
import { detailQuery, listQuery } from './options';

export function useInstances() {
  return useQuery(listQuery);
}

export function useInstance(id: string) {
  return useQuery(detailQuery(id));
}

export function useCreateInstance() {
  const queryClient = useQueryClient();
  return useMutation({
    meta: { inlineError: true },
    mutationFn: (instance: NewInstance) => instanceApi.create(instance),
    onSuccess: (instance) => {
      queryClient.setQueryData(detailQuery(instance.id).queryKey, instance);
      queryClient.invalidateQueries(listQuery);
    },
  });
}

export function useUpdateInstance(id: string) {
  const queryClient = useQueryClient();
  return useMutation({
    meta: { inlineError: true },
    mutationFn: (update: InstanceUpdate) => instanceApi.update(id, update),
    onSuccess: (instance: Instance) => {
      queryClient.setQueryData(detailQuery(id).queryKey, instance);
      queryClient.invalidateQueries(listQuery);
    },
  });
}

async function removeOrGone(id: string) {
  try {
    await instanceApi.remove(id);
  } catch (error) {
    if (!isNotFound(error)) throw error;
  }
}

export function useRemoveInstance() {
  const queryClient = useQueryClient();
  return useMutation({
    meta: { inlineError: true },
    mutationFn: (instance: Instance) => removeOrGone(instance.id),
    onSuccess: (_, instance) => {
      queryClient.removeQueries(detailQuery(instance.id));
      notify({
        level: 'success',
        title: m['app.instances.notice.removed']({ name: instance.name }),
      });
    },
    onSettled: () => queryClient.invalidateQueries(listQuery),
  });
}

export function useOpenInstanceFolder() {
  return useMutation({ mutationFn: instanceApi.openFolder });
}
