import { type PageSize, pageSize } from '../../ts/guards.ts';
const list = (size: PageSize): number => size;
export const handler = (q: URLSearchParams): number | undefined => {
  const size = pageSize(q.get("limit"));
  return size && list(size);
};
