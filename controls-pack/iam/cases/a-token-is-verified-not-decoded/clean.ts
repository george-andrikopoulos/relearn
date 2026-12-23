import { type RawToken } from '../../ts/identity.ts';
export const who = async (t: RawToken, verify: (t: string) => Promise<{ iss: string; sub: string }>): Promise<string> => (await t.verified(verify)).identity;
