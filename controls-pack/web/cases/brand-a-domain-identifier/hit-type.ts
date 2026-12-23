import { type Brand, branded } from '../../lib/brand.ts';
type UserId = Brand<string, 'UserId'>; type OrderId = Brand<string, 'OrderId'>; type Cents = Brand<number, 'Cents'>; type Dollars = Brand<number, 'Dollars'>;
declare const user: UserId; declare const order: OrderId; declare const cents: Cents; declare const dollars: Dollars;
declare function ship(user: UserId, order: OrderId): void;
ship(order, user); // want TS2345
ship('u_1', order); // want TS2345
export const sum = cents + dollars; // want relearn/mixed-brands
export const more = cents > dollars; // want relearn/mixed-brands
export const make = branded('X', /x/);
