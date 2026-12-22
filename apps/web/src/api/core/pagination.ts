import type { Paginated } from '../generated/desktop';

export type { Page, PageInfo, Paginated } from '../generated/desktop';

export const allItems = <T>({ pages }: { pages: Paginated<T>[] }): T[] =>
  pages.flatMap((page) => page.data);

export const nextPage = ({ pagination }: Paginated<unknown>) =>
  pagination.page < pagination.totalPages ? pagination.page + 1 : undefined;
