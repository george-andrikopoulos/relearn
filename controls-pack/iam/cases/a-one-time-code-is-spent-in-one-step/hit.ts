// expect: TS2673
import { Spent } from '../../ts/identity.ts';
const session = (s: Spent<number>): number => s.redeem();
export const signIn = (valid: boolean): number => (valid ? session(new Spent(7)) : 0);
