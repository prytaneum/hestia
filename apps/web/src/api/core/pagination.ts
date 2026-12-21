export interface Page {
  limit: number;
  offset: number;
}

export interface Paginated<T> {
  items: T[];
  total: number;
  limit: number;
  offset: number;
}

export const firstPage: Page = { limit: 50, offset: 0 };
