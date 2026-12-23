function format(price: number, digits = 2): string { return price.toFixed(digits); }
function save(options?: unknown): void { console.log(options); }
export const a = ['1', '2'].map(parseInt); // want relearn/bare-callback
export const b = [1, 2].map(format); // want relearn/bare-callback
[3, 1].forEach(console.log); // want relearn/bare-callback
export const biggest = [3, 1].map(Math.max); // want relearn/bare-callback
export const button = <button type="button" onClick={save}>Save</button>; // want relearn/bare-callback
export function connect(host: string, port: number, user: string, retry: number): string { return host + user + String(port + retry); } // want max-params
