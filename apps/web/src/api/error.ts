export interface AppError {
  code: string;
  params?: Record<string, string>;
  detail?: string;
}
