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

export const firstPage: Page = { page: 1, pageSize: 50 };

export const items = <T>(page: Paginated<T>): T[] => page.data;

export const allItems = <T>({ pages }: { pages: Paginated<T>[] }): T[] =>
  pages.flatMap(items);

export const nextPage = ({ pagination }: Paginated<unknown>) =>
  pagination.page < pagination.totalPages ? pagination.page + 1 : undefined;
