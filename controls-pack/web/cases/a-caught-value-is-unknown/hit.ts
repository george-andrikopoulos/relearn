class OrderFailed extends Error { readonly id: string; constructor(id: string, options?: ErrorOptions) { super('order failed', options); this.id = id; } }
export async function f(charge: () => Promise<void>): Promise<string> {
  try { await charge(); } catch (err) { return err.message; } // want TS18046
  try { await charge(); } catch (e: any) { console.log(e); } // want @typescript-eslint/no-explicit-any
  try { await charge(); } catch (err) { console.log(err); throw new OrderFailed('1'); } // want relearn/cause-kept
  try { await charge(); } catch (err) { throw new OrderFailed(String(err)); } // want relearn/cause-kept
  try { await charge(); } catch { throw new OrderFailed('1'); } // want relearn/cause-kept
  await charge().catch((err: unknown) => { console.log(err); throw new OrderFailed('1'); }); // want relearn/cause-kept
  await charge().catch((err) => { console.log(err); }); // want @typescript-eslint/use-unknown-in-catch-callback-variable
  if (Math.random() > 2) throw 'text'; // want @typescript-eslint/only-throw-error
  throw new Error('order 1 failed'); // want no-restricted-syntax
}
export const isDeclined = (err: Error): boolean => err.message.includes('declined'); // want no-restricted-syntax
