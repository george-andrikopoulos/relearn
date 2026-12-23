/** @param {number} n */
export function twice(n) { return n * 2; }
twice('4'); // want TS2345
const o = { retries: 1 };
o.retires = 2; // want TS2551
export function thrice(n) { return n * 3; } // want TS7006
export default o;
