import type { DeepReadonly } from '../../lib/deep-readonly.ts';
declare const config: DeepReadonly<{ limits: { max: number }; hosts: string[]; seen: Map<string, number> }>;
config.limits.max = 99; // want TS2540
config.hosts.push('x'); // want TS2339
config.seen.set('x', 1); // want TS2339
export {};
