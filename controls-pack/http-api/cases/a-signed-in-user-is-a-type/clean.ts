import { SignedIn } from '../../ts/guards.ts';
const orders = (me: SignedIn): string => me.subject;
export const handler = async (r: Request, session: (r: Request) => Promise<string | undefined>): Promise<string | undefined> => {
  const me = await SignedIn.from(r, session);
  return me && orders(me);
};
