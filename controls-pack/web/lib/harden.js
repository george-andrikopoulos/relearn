// [R:a-dictionary-is-a-map] `node --disable-proto=throw --import ./lib/harden.js main.js`, and in the test runner.
// No code in the process, a package's merge included, can then add a property to every object.
Object.freeze(Object.prototype);
Object.freeze(Array.prototype);
Object.freeze(Function.prototype);
