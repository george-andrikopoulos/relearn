interface State { items: number[]; limits: { max: number } }
export function a(xs: number[], o: State): void { xs.push(1); o.items = []; } // want relearn/shared-after-copy no-param-reassign
export function b(state: State): State { const next = { ...state }; next.items.push(1); return next; } // want relearn/shared-after-copy
export function c(state: State): State { const next = { ...state }; next.limits.max = 9; return next; } // want relearn/shared-after-copy
export function d(rows: { n: number }[]): unknown { const next = [...rows]; for (const i of [0]) { next[i]!.n = 2; } return next; } // want relearn/shared-after-copy
export type Config = Readonly<State>; // want @typescript-eslint/no-restricted-types
