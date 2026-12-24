// The lint table. Each entry names the relearn rule it holds. Copy it with eslint-plugin-relearn/ and lib/.
import js from '@eslint/js';
import comments from '@eslint-community/eslint-plugin-eslint-comments';
import { createNodeResolver, importX } from 'eslint-plugin-import-x';
import a11y from 'eslint-plugin-jsx-a11y';
import n from 'eslint-plugin-n';
import noUnsanitized from 'eslint-plugin-no-unsanitized';
import redos from 'eslint-plugin-redos';
import regexp from 'eslint-plugin-regexp';
import unicorn from 'eslint-plugin-unicorn';
import { defineConfig } from 'eslint/config';
import tseslint from 'typescript-eslint';
import relearn from './eslint-plugin-relearn/index.js';

const ban = (selector, message) => ({ selector, message });
const property = (object, name, message) => ({ object, property: name, message });
const JSON_IN = 'parseJson in lib/json.ts: it answers unknown, and refuses an id that would be rounded';
const JSON_OUT = 'toJson in lib/json.ts: it refuses what would vanish';
const FETCH = 'ask or askJson in lib/http.ts: it checks the status and has a time limit';
const TIMER = 'sleep or repeat in lib/timers.ts: a delay over 24.8 days cannot be made, and runs do not overlap';

export default defineConfig({ ignores: ['eslint-plugin-relearn/**', 'html/**', 'tools/*.mjs', 'run.mjs', 'cases/*/hit/**', 'cases/*/clean/**', '*.js', '.*.mjs'] }, js.configs.recommended, tseslint.configs.strictTypeChecked, {
  languageOptions: { globals: { window: 'readonly', self: 'readonly' }, parserOptions: { projectService: true, tsconfigRootDir: import.meta.dirname } },
  linterOptions: { reportUnusedDisableDirectives: 'error' },
  plugins: { relearn, comments, 'import-x': importX, 'jsx-a11y': a11y, n, 'no-unsanitized': noUnsanitized, redos, regexp, unicorn },
  settings: {
    'import-x/extensions': ['.ts', '.tsx', '.js', '.jsx', '.cjs'], 'import-x/parsers': { '@typescript-eslint/parser': ['.ts', '.tsx'] },
    'import-x/resolver-next': [createNodeResolver({ extensions: ['.ts', '.tsx', '.js', '.jsx'], extensionAlias: { '.js': ['.ts', '.tsx', '.js'] } })] },
  rules: {
    // [R:a-binding-is-const-and-never-var]
    'no-var': 'error', 'prefer-const': 'error', 'no-undef': 'error', 'no-unreachable': 'error', 'no-implicit-globals': 'error', strict: 'error',
    // [R:a-callback-receives-more-than-you-named]
    'relearn/bare-callback': 'error', 'max-params': ['error', 3],
    // [R:a-callback-you-were-given-can-throw]
    'relearn/callback-last': 'error',
    // [R:a-caught-value-is-unknown] (and tsc `strict`)
    'preserve-caught-error': ['error', { requireCatchParameter: true }], 'relearn/cause-kept': 'error',
    // [R:a-date-string-says-its-zone]
    'relearn/date-names-its-zone': 'error',
    // [R:a-dictionary-is-a-map]
    'relearn/dictionary-is-a-map': 'error', 'no-proto': 'error', 'no-prototype-builtins': 'error',
    // [R:a-global-regex-keeps-its-place]
    'relearn/stateful-regex': 'error', 'relearn/given-regex': 'error', 'unicorn/no-unsafe-string-replacement': 'error',
    // [R:a-key-press-may-belong-to-the-input-method]
    'relearn/keys-through-own-key': 'error',
    // [R:a-layout-follows-the-text-direction] the style sheets are read by stylelint
    'relearn/arrow-keys-ask-direction': 'error', 'relearn/physical-side': 'error',
    // [R:focus-moves-out-before-a-part-is-hidden]
    'relearn/hidden-by-hand': 'error',
    // [R:an-optional-property-says-if-undefined-fits] with exactOptionalPropertyTypes in tsconfig.json
    'relearn/optional-takes-undefined': 'error', 'relearn/defaults-by-spread': 'error',
    // [R:a-type-over-a-union-says-if-it-distributes]
    'relearn/flattened-union': 'error',
    // [R:a-listener-is-removed-by-its-owner]
    'relearn/listener-has-an-owner': 'error', 'unicorn/no-invalid-remove-event-listener': 'error',
    // [R:a-long-task-blocks-every-other]
    'n/no-sync': ['error', { allowAtRootLevel: true }], '@typescript-eslint/require-await': 'error', '@typescript-eslint/await-thenable': 'error',
    // [R:a-number-is-not-an-integer]
    'relearn/text-to-number': 'error', 'no-loss-of-precision': 'error', 'use-isnan': 'error',
    // [R:a-regex-can-take-exponential-time] `automaton` proves a pattern or gives up, and `ignoreErrors: false` reports giving up
    'redos/no-vulnerable': ['error', { ignoreErrors: false, checker: 'automaton', timeout: 10_000 }], 'relearn/pattern-from-text': 'error',
    // [R:a-string-is-counted-in-code-units]
    'relearn/text-cut': 'error', 'relearn/text-limit': 'error', 'relearn/chunk-decoded-alone': 'error',
    // [R:an-array-is-walked-with-for-of] (and ForInStatement below)
    'no-sparse-arrays': 'error', 'unicorn/no-new-array': 'error',
    // [R:an-error-event-needs-a-listener]
    'relearn/emitter-has-error-listener': 'error',
    // [R:an-import-cycle-reads-a-name-too-early] without the resolver above it finds nothing behind a `.js` import of a `.ts` file. It does not follow
    // `require`, so `require` is refused, in .cjs files too: a CommonJS project that turns that off has no control here.
    'import-x/no-cycle': 'error', '@typescript-eslint/no-require-imports': 'error',
    // [R:every-promise-is-awaited-or-handled] `ignoreVoid: false`, or `void save()` hides a rejection
    '@typescript-eslint/no-floating-promises': ['error', { ignoreVoid: false }], '@typescript-eslint/return-await': ['error', 'in-try-catch'],
    // [R:nullish-is-not-falsy]
    eqeqeq: 'error', '@typescript-eslint/prefer-nullish-coalescing': 'error',
    '@typescript-eslint/strict-boolean-expressions': ['error', { allowString: false, allowNumber: false, allowNullableObject: false }],
    // [R:readonly-is-a-compile-time-promise]
    'no-param-reassign': ['error', { props: true }], 'relearn/shared-after-copy': 'error',
    '@typescript-eslint/no-restricted-types': ['error', { types: { Readonly: 'it is one level deep: DeepReadonly in lib/deep-readonly.ts' } }],
    // [R:sort-takes-a-comparator] `allowExpressionStatement: false`, or `xs.sort(f);` on its own line passes
    '@typescript-eslint/require-array-sort-compare': ['error', { ignoreStringArrays: false }], 'unicorn/no-array-sort': ['error', { allowExpressionStatement: false }],
    // [R:state-read-before-an-await-is-stale-after-it]
    'require-atomic-updates': 'error', 'relearn/shared-state-in-async': 'error',
    // [R:text-never-becomes-html]
    'no-unsanitized/property': 'error', 'no-unsanitized/method': 'error', 'no-script-url': 'error', 'relearn/address-is-safe': 'error',
    // [R:a-bundler-strips-types-it-never-checks] and every exception has a reason beside it
    '@typescript-eslint/ban-ts-comment': ['error', { minimumDescriptionLength: 10 }], 'comments/require-description': 'error', 'comments/no-unlimited-disable': 'error',
    // [R:a-discriminated-union-ends-in-never]
    '@typescript-eslint/switch-exhaustiveness-check': ['error', { requireDefaultForNonUnion: true, considerDefaultExhaustiveForUnions: false }], 'relearn/state-as-flags': 'error',
    // [R:a-response-is-unknown-until-parsed] (and no-unsafe-* of strictTypeChecked)
    'relearn/claimed-type': 'error', 'n/no-process-env': 'error',
    // [R:any-as-and-bang-switch-the-checker-off]
    '@typescript-eslint/no-unsafe-type-assertion': 'error',
    // [R:brand-a-domain-identifier]
    'relearn/primitive-alias': 'error', 'relearn/mixed-brands': 'error',
    // [R:a-control-is-a-native-element] [R:every-field-has-a-label] [R:an-image-says-what-it-is-for], in JSX
    'jsx-a11y/no-static-element-interactions': 'error', 'jsx-a11y/click-events-have-key-events': 'error', 'jsx-a11y/anchor-is-valid': 'error', 'jsx-a11y/prefer-tag-over-role': 'error',
    'jsx-a11y/no-noninteractive-element-interactions': 'error', 'jsx-a11y/role-supports-aria-props': 'error',
    'jsx-a11y/label-has-associated-control': ['error', { assert: 'either' }], 'jsx-a11y/control-has-associated-label': ['error', { ignoreElements: ['td', 'th'] }],
    'jsx-a11y/alt-text': 'error', 'jsx-a11y/img-redundant-alt': 'error', 'jsx-a11y/no-noninteractive-tabindex': 'error', 'jsx-a11y/tabindex-no-positive': 'error',

    // The raw calls that a wrapper in lib/ replaces.
    'no-restricted-globals': ['error', { globals: [{ name: 'fetch', message: FETCH }, { name: 'setInterval', message: TIMER }, { name: 'setTimeout', message: TIMER }], checkGlobalObject: true, globalObjects: ['window', 'self'] }],
    'no-restricted-properties': ['error',
      property('globalThis', 'fetch', FETCH), property('window', 'fetch', FETCH), property('JSON', 'parse', JSON_IN), property('JSON', 'stringify', JSON_OUT), property('AbortSignal', 'timeout', 'timeLimit in lib/timers.ts'), property('Object', 'assign', 'a spread, or a Map for keys from outside')],
    'no-restricted-imports': ['error', { paths: [
      { name: 'node-fetch', message: FETCH }, { name: 'undici', importNames: ['fetch', 'request'], message: FETCH },
      { name: 'node:timers', message: TIMER }, { name: 'node:timers/promises', message: TIMER }, { name: 'timers/promises', message: TIMER }] }],
    'no-restricted-syntax': ['error',
      ban('ForInStatement', '[R:an-array-is-walked-with-for-of] for...of, or Object.entries'),
      ban('CallExpression[callee.name="Array"]', '[R:an-array-is-walked-with-for-of] Array.from({ length }, f): a hole is skipped by map'),
      ban('CallExpression[callee.name="Boolean"], CallExpression > Identifier.arguments[name="Boolean"]', '[R:nullish-is-not-falsy] 0 and "" are values: write the comparison you mean'),
      ban('AssignmentExpression[operator="||="]', '[R:nullish-is-not-falsy] ||= replaces 0, "" and false too: write ??='),
      ban('TSEnumDeclaration', '[R:a-discriminated-union-ends-in-never] a union of literals'),
      ban('CallExpression[callee.property.name="json"][arguments.length=0]', `[R:a-response-is-unknown-until-parsed] ${JSON_IN}`),
      ban('CallExpression[callee.property.name="json"][arguments.length>0]', `[R:json-drops-what-it-cannot-say] send ${JSON_OUT}`),
      ban('ThrowStatement > NewExpression[callee.name="Error"]', '[R:a-caught-value-is-unknown] a class that names the failure, with its values as fields'),
      ban('CallExpression[callee.property.name=/^(includes|startsWith|endsWith|match|indexOf)$/][callee.object.property.name="message"]', '[R:a-caught-value-is-unknown] branch on the class or a code, not on the text'),
      ban('JSXAttribute[name.name="dangerouslySetInnerHTML"]', '[R:text-never-becomes-html] ordinary interpolation; sanitised rich text needs its reason here'),
      ban('AssignmentExpression[left.property.name="srcdoc"], CallExpression[callee.property.name=/^(createContextualFragment|setHTMLUnsafe|parseFromString)$/]', '[R:text-never-becomes-html] textContent'),
      ban('VariableDeclarator[definite=true], PropertyDefinition[definite=true]', '[R:any-as-and-bang-switch-the-checker-off] `!` claims a value that nobody set'),
      ban('JSXElement > JSXOpeningElement[name.name="button"]:not(:has(JSXAttribute[name.name="type"]))', '[R:a-control-is-a-native-element] write the type: the default submits the form'),
    ],
  },
}, {
  // The checker knows every name in TypeScript; in plain JavaScript both look.
  files: ['**/*.{ts,tsx}'], rules: { 'no-undef': 'off' },
}, {
  files: ['**/*.cjs'], languageOptions: { sourceType: 'commonjs', globals: { require: 'readonly', module: 'writable', exports: 'writable', __dirname: 'readonly' } }, rules: { 'no-implicit-globals': 'off' },
}, {
  files: ['**/*.{js,mjs,cjs,jsx}'], languageOptions: { globals: { console: 'readonly', URL: 'readonly', AbortSignal: 'readonly', AbortController: 'readonly', process: 'readonly', window: 'readonly', document: 'readonly' } },
});
