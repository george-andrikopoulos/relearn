import type { DeepReadonly } from '../../lib/deep-readonly.ts';
interface State { items: number[]; limits: { max: number } }
export const a = (xs: readonly number[]): number[] => [...xs, 1];
export const b = (state: DeepReadonly<State>): DeepReadonly<State> => ({ ...state, items: [...state.items, 1] });
export function c(state: State): State { const next = { ...state, items: [...state.items] }; next.items.push(1); return next; }
