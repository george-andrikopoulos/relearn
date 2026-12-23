function format(price: number, digits = 2): string { return price.toFixed(digits); }
function save(options?: unknown): void { console.log(options); }
function double(n: number): number { return n * 2; }
export const a = [1, 2].map((n) => format(n));
export const b = [1, 2].map(String).concat([1, 2].map(double).map(String));
export const button = <button type="button" onClick={() => { save(); }}>Save</button>;
export function connect({ host, port }: { host: string; port: number }): string { return host + String(port); }
