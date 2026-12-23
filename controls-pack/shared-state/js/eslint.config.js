// [R:an-argument-is-read-not-edited]: for code with no types. It misses an edit through a method
// (list.push), through a second name for the argument, and through Object.assign.
export default [{ files: ["**/*.js", "**/*.mjs"], rules: { "no-param-reassign": ["error", { props: true }] } }];
