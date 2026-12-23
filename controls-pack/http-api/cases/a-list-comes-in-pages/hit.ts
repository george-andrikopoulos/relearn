// expect: TS2345
import { type PageSize, pageSize } from '../../ts/guards.ts';
const list = (size: PageSize): number => size;
export const handler = (q: URLSearchParams): number => list(Number(q.get("limit")));
