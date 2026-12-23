// expect: TS2673
import { SignedIn } from '../../ts/guards.ts';
const orders = (me: SignedIn): string => me.subject;
export const handler = (r: Request): string => orders(new SignedIn(r.headers.get("x-user") ?? ""));
