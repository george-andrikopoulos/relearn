// [R:a-callback-you-were-given-can-throw] Wrap each function you are given at the place where you receive it.
// The wrapped one never throws and never rejects, so your next line always runs.
export type Guarded<A extends readonly unknown[]> = (...args: A) => void;

export function guard<A extends readonly unknown[]>(handler: ((...args: A) => unknown) | undefined, report: (error: unknown) => void): Guarded<A> {
  const tell = (error: unknown): void => {
    try { report(error); } catch { /* the reporter failed: there is nobody left to tell */ }
  };
  return (...args) => {
    try {
      Promise.resolve(handler?.(...args)).catch(tell);
    } catch (error) {
      tell(error);
    }
  };
}
