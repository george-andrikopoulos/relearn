// expect: TS2339
import { type Unchecked } from '../../ts/identity.ts';
export const show = (d: Unchecked<{ text: string }>): string => d.text;
