// expect: TS2673
import { Change } from '../../ts/guards.ts';
const remove = (_by: Change, id: number): number => id;
export const onGet = (id: number): number => remove(new Change(), id);
