import { useMutation } from '@tanstack/react-query';

import { authApi } from '@/api/auth';
import { toAppError } from '@/lib/errors';

import { authStore } from '../store';
import { useInvalidateAuth } from './accounts';

export function useLogin() {
  const invalidate = useInvalidateAuth();
  const { loginStarted, loginFinished, loginFailed } = authStore.actions;

  return useMutation({
    meta: { inlineError: true },
    mutationFn: authApi.login,
    onMutate: loginStarted,
    onSuccess: loginFinished,
    onError: (error) => {
      const appError = toAppError(error);
      if (appError.code === 'auth.cancelled') loginFinished();
      else loginFailed(appError);
    },
    onSettled: invalidate,
  });
}
