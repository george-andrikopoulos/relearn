import { Spent } from '../../ts/identity.ts';
const session = (s: Spent<number>): number => s.redeem();
export const signIn = async (code: string, remove: (h: string) => Promise<number | undefined>): Promise<number | undefined> => {
  const s = await Spent.by(code, remove);
  return s && session(s);
};
