export const VIEWS = ['grid', 'list'] as const;

export type View = (typeof VIEWS)[number];
