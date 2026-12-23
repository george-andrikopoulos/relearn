import { type Brand, branded } from '../../lib/brand.ts';
export type UserId = Brand<string, 'UserId'>;
export const userId: (text: string) => UserId = branded('UserId', /^u_[a-z0-9]{12}$/);
export type OrderId = Brand<string, 'OrderId'>;
export type Mode = 'read' | 'write';
declare function ship(user: UserId, order: OrderId): void;
export const f = (user: UserId, order: OrderId): void => { ship(user, order); };
export const total = (a: Brand<number, 'Cents'>, b: Brand<number, 'Cents'>): number => a + b;
