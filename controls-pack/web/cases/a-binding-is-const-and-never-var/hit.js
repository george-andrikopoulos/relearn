export const later = [];
for (var i = 0; i < 3; i++) later.push(() => i); // want no-var
let limit = 3; // want prefer-const
export function f() { totl = limit; } // want no-undef
/** @returns {{ a: number } | undefined} */
export function g() {
  return
  { a: 1 } // want no-unreachable TS7027
}
