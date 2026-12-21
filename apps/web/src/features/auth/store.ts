import { createStore, useSelector } from '@tanstack/react-store';

import type { AppError } from '@/api/core/error';

export type LoginState =
  | { status: 'idle' }
  | { status: 'waiting' }
  | { status: 'error'; error: AppError };

const idle: LoginState = { status: 'idle' };

export const authStore = createStore(
  { login: idle as LoginState },
  ({ setState }) => ({
    loginStarted: () => setState(() => ({ login: { status: 'waiting' } })),
    loginFinished: () => setState(() => ({ login: idle })),
    loginFailed: (error: AppError) =>
      setState(() => ({ login: { status: 'error', error } })),
  }),
);

export function useLoginState(): LoginState {
  return useSelector(authStore, (state) => state.login);
}

export function loginError(state: LoginState): AppError | null {
  return state.status === 'error' ? state.error : null;
}
