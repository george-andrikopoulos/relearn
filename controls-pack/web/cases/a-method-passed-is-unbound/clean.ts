class Uploader { #count = 0; readonly done = (): void => { this.#count++; }; add(): void { this.#count++; } get count(): number { return this.#count; } }
const u = new Uploader();
export const f = (on: (g: () => void) => void): void => { on(u.done); on(() => { u.add(); }); };
export function count(this: { n: number }): number { return this.n; }
