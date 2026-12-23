class Uploader { #count = 0; done(): void { this.#count++; } get count(): number { return this.#count; } }
const u = new Uploader();
export const f = (on: (g: () => void) => void): void => { on(u.done); }; // want @typescript-eslint/unbound-method
const { done } = u; // want @typescript-eslint/unbound-method
export const g = (p: Promise<void>): Promise<void> => p.then(u.done); // want @typescript-eslint/unbound-method
export function count() { return this.n; } // want TS2683
done();
