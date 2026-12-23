import { Change } from '../../ts/guards.ts';
const remove = (_by: Change, id: number): number => id;
export const onPost = (r: Request, id: number): number | undefined => {
  const change = Change.from(r.method, r.headers, new Set(['https://own.example']));
  return change && remove(change, id);
};
