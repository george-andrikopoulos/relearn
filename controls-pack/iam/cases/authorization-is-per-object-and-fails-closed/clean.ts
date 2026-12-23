import { type Unchecked } from '../../ts/identity.ts';
export const show = async (d: Unchecked<{ text: string }>, policy: () => Promise<boolean>): Promise<string | undefined> => (await d.allowed(policy))?.text;
