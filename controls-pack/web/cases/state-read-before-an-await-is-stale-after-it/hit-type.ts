import { Shared } from '../../lib/shared.ts';
declare function cost(): Promise<number>;
const balance = new Shared(100);
balance.update(async (now) => now - (await cost())); // want TS2322
balance.now = 3; // want TS2540
const anything = new Shared<unknown>(1);
anything.update(async () => cost()); // want TS2322
