// expect: TS2322
import { status } from '../../ts/guards.ts';
export const answer = (): number => status({ kind: "gone_wrong" });
