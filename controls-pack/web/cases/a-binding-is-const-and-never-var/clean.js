/** @type {(() => number)[]} */
export const later = [];
for (let i = 0; i < 3; i++) later.push(() => i);
export function g() {
  return { a: 1 };
}
