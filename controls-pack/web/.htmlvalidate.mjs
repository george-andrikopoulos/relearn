// The HTML table. Run it over templates and over generated pages alike: `html-validate "**/*.html"`.
import relearn from './html/html-validate-plugin.js';

export default {
  root: true,
  extends: ['html-validate:recommended', 'html-validate:document', 'html-validate:a11y'],
  plugins: [relearn],
  rules: {
    // [R:a-control-is-a-native-element]
    'relearn/click-on-text': 'error', 'prefer-native-element': 'error', 'no-implicit-button-type': 'error', 'element-permitted-content': 'error', 'aria-label-misuse': 'error',
    // [R:a-page-starts-with-five-lines]
    'relearn/page-start': 'error', 'missing-doctype': 'error',
    // [R:a-page-states-what-it-may-load]
    'relearn/inline-script': 'error', 'require-csp-nonce': ['error', { tags: ['script'] }], 'require-sri': ['error', { target: 'crossorigin' }],
    // [R:a-table-holds-data-and-names-its-headers]
    'relearn/table-headers': 'error',
    // [R:an-id-names-one-element-that-exists]
    'no-dup-id': 'error', 'no-missing-references': 'error', 'relearn/reference': 'error',
    // [R:an-image-says-what-it-is-for]
    'relearn/image-text': 'error',
    // [R:every-field-has-a-label]
    'relearn/field-label': 'error', 'input-missing-label': 'error',
    // [R:focus-is-seen-and-comes-back]
    'relearn/focus-order': 'error',
    // [R:headings-and-landmarks-are-the-outline]
    'relearn/outline': 'error', 'heading-level': 'error',
    // Style of writing, which no rule of ours asks for.
    'no-inline-style': 'off', 'long-title': 'off', 'no-implicit-input-type': 'off', 'tel-non-breaking': 'off', 'doctype-style': 'off', 'void-style': 'off', 'no-trailing-whitespace': 'off',
  },
};
