import { queryOptions, useQuery } from '@tanstack/react-query';
import { instanceSessionPrefix } from '@/lib/process-id';
import { m } from '@/paraglide/messages.js';
import type {
  InstanceCreateParams,
  InstanceInfo,
  InstanceLaunchDone,
  InstanceServersWriteResult,
  InstanceUpdateDone,
  InstanceUpdateParams,
  QuickPlay,
  Replace,
} from '../api';
import * as entry from '../api/entry';
import * as icons from '../api/icons';
import * as api from '../api/instance';
import { entryTarget, keys } from './core/keys';
import { mutation } from './core/mutation';
import { jobMutation, subjectName } from './jobs';
import { type LogsOptions, type LogsResult, useFollowedLogs } from './logs';

const target = (id: string) => entryTarget('instance', id);

interface LaunchVars {
  id: string;
  newSession?: boolean;
  quickPlay?: QuickPlay;
  replace?: Replace;
}

interface StopVars {
  id: string;
  session?: string;
}

export const instanceQueries = {
  list: () =>
    queryOptions({
      queryKey: keys.instances.list(),
      queryFn: () => api.list().then(icons.allowed),
    }),
  recent: () =>
    queryOptions({
      queryKey: keys.instances.recent(),
      queryFn: () => api.recent(),
    }),
  info: (id: string) =>
    queryOptions({
      queryKey: keys.instances.info(id),
      queryFn: () => api.info(id),
      staleTime: 60_000,
    }),
  worlds: (id: string) =>
    queryOptions({
      queryKey: keys.instances.worlds(id),
      queryFn: () => api.worlds(id),
    }),
  servers: (id: string) =>
    queryOptions({
      queryKey: keys.instances.servers(id),
      queryFn: () => api.servers(id),
    }),
  serverStatus: (address: string) =>
    queryOptions({
      queryKey: keys.instances.serverStatus(address),
      queryFn: () => api.pingAddress(address),
      meta: { silent: true },
      staleTime: 30_000,
      retry: false,
    }),
  logs: (id: string, options: { session?: string; tail?: number } = {}) =>
    queryOptions({
      queryKey: keys.instances.logs(id, options.session, options.tail),
      queryFn: () => entry.logs(target(id), options),
    }),
};

export const instanceMutations = {
  create: () =>
    mutation<InstanceInfo, Partial<InstanceCreateParams>>({
      mutationKey: [...keys.instances.all, 'create'],
      mutationFn: (params) => api.create(params),
      invalidates: () => [keys.instances.list()],
    }),
  update: (id: string) =>
    jobMutation<
      InstanceUpdateDone,
      Omit<InstanceUpdateParams, 'instance' | 'id'>
    >({
      mutationKey: [...keys.instances.detail(id), 'update'],
      meta: () => ({
        channel: 'instance.update',
        subject: { kind: 'instance', id },
      }),
      run: (params, job) => api.update({ ...params, instance: id }, job),
      invalidates: () => [
        keys.instances.list(),
        keys.instances.detail(id),
        keys.instances.info(id),
      ],
      notify: {
        done: (done) => ({
          title: m['app.toast.updated']({ name: done.instance.name }),
          failures: { failed: done.failures.length },
          warnings: done.warnings,
        }),
      },
    }),
  serverEdit: (id: string) =>
    mutation<
      InstanceServersWriteResult,
      {
        server?: string;
        name: string;
        address: string;
        acceptTextures: boolean;
      }
    >({
      mutationKey: [...keys.instances.servers(id), 'edit'],
      mutationFn: (params) => api.serverEdit({ ...params, instance: id }),
      invalidates: () => [keys.instances.servers(id)],
    }),
  serverRemove: (id: string) =>
    mutation<InstanceServersWriteResult, string>({
      mutationKey: [...keys.instances.servers(id), 'remove'],
      mutationFn: (server) => api.serverRemove(id, server),
      invalidates: () => [keys.instances.servers(id)],
    }),
  serversArrange: (id: string) =>
    mutation<InstanceServersWriteResult, string[]>({
      mutationKey: [...keys.instances.servers(id), 'arrange'],
      mutationFn: (order) => api.serversArrange(id, order),
      invalidates: () => [keys.instances.servers(id)],
    }),
  launchAny: () =>
    jobMutation<InstanceLaunchDone, LaunchVars>({
      mutationKey: [...keys.instances.all, 'launch'],
      meta: ({ id, quickPlay }) => ({
        channel: 'instance.launch',
        subject: { kind: 'instance', id },
        target: quickPlay?.target,
      }),
      run: ({ id, newSession, quickPlay, replace }, job) =>
        api.launch({ instance: id, newSession, quickPlay, replace }, job),
      invalidates: ({ id }) => [
        keys.instances.list(),
        keys.instances.detail(id),
        keys.accounts.all,
      ],
      notify: {
        done: (done, { id }) =>
          done.warnings.length > 0
            ? {
                title: m['app.toast.started']({
                  name: subjectName({ kind: 'instance', id }),
                }),
                warnings: done.warnings,
              }
            : null,
      },
    }),
  stopAny: () =>
    mutation<void, StopVars>({
      mutationKey: [...keys.instances.all, 'stop'],
      mutationFn: ({ id, session }) => entry.stop(target(id), session),
      invalidates: ({ id }) => [
        keys.instances.list(),
        keys.instances.detail(id),
      ],
    }),
};

export function useInstances() {
  return useQuery({
    ...instanceQueries.list(),
    select: (instances) => instances.map(icons.withUrl),
  });
}

export function useInstance(id: string) {
  return useQuery({
    ...instanceQueries.list(),
    select: (instances: InstanceInfo[]) => {
      const instance = instances.find((entry) => entry.id === id);
      return instance ? icons.withUrl(instance) : null;
    },
  });
}

export function useInstanceLogs(
  id: string,
  options: LogsOptions & { session?: string } = {},
): LogsResult {
  const query = useQuery({
    ...instanceQueries.logs(id, {
      session: options.session,
      tail: options.tail,
    }),
    staleTime: options.follow ? Number.POSITIVE_INFINITY : undefined,
  });
  const session = options.session;
  return useFollowedLogs(
    query,
    options.follow
      ? (processId) =>
          session
            ? processId === session
            : processId.startsWith(instanceSessionPrefix(id))
      : null,
    options.limit,
  );
}
