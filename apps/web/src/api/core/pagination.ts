export interface Page {
  page: number;
  pageSize: number;
}

export interface PageInfo {
  page: number;
  pageSize: number;
  totalItems: number;
  totalPages: number;
}

export interface Paginated<T> {
  data: T[];
  pagination: PageInfo;
}

export const allItems = <T>({ pages }: { pages: Paginated<T>[] }): T[] =>
  pages.flatMap((page) => page.data);

export const nextPage = ({ pagination }: Paginated<unknown>) =>
  pagination.page < pagination.totalPages ? pagination.page + 1 : undefined;
