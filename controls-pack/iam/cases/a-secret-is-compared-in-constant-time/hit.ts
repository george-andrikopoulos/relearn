// expect: TS2367
import { type Secret } from '../../ts/identity.ts';
export const same = (key: Secret, given: string): boolean => key === given;
