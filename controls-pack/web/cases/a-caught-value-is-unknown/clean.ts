class CardDeclined extends Error {}
class OrderFailed extends Error { readonly id: string; constructor(id: string, options?: ErrorOptions) { super('order failed', options); this.id = id; } }
export async function f(charge: () => Promise<void>): Promise<string> {
  try { await charge(); } catch (err) {
    if (err instanceof CardDeclined) return 'later';
    throw new OrderFailed('1', { cause: err });
  }
  await charge().catch((err: unknown) => { throw new OrderFailed('1', { cause: err }); });
  return 'paid';
}
