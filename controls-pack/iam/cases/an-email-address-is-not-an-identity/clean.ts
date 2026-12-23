import { type Identity, type Verified } from '../../ts/identity.ts';
export const account = (all: Map<Identity, number>, who: Verified): number | undefined => all.get(who.identity);
