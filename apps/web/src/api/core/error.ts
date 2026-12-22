import type { ErrorPayload } from '../generated/desktop';

export type AppError = Pick<ErrorPayload, 'code'> & Partial<ErrorPayload>;
