// ESLint rules for mistakes that no published plugin reports. Each names the relearn rule it holds.
// Most of them read types, so a project needs `parserOptions.projectService` (eslint.config.js sets it).
// A rule that cannot read types throws; it never passes quietly.
import { bareCallback, callbackLast, emitterHasErrorListener, keysThroughOwnKey, listenerHasAnOwner, sharedStateInAsync } from './callbacks.js';
import { addressIsSafe, causeKept, claimedType, mixedBrands, primitiveAlias, stateAsFlags } from './types.js';
import { dateNamesItsZone, dictionaryIsAMap, patternFromText, sharedAfterCopy, statefulRegex, textCut, textToNumber } from './values.js';

export default {
  meta: { name: 'relearn', version: '1.0.0' },
  rules: {
    'address-is-safe': addressIsSafe,
    'bare-callback': bareCallback,
    'callback-last': callbackLast,
    'cause-kept': causeKept,
    'claimed-type': claimedType,
    'date-names-its-zone': dateNamesItsZone,
    'dictionary-is-a-map': dictionaryIsAMap,
    'emitter-has-error-listener': emitterHasErrorListener,
    'keys-through-own-key': keysThroughOwnKey,
    'listener-has-an-owner': listenerHasAnOwner,
    'mixed-brands': mixedBrands,
    'pattern-from-text': patternFromText,
    'primitive-alias': primitiveAlias,
    'shared-after-copy': sharedAfterCopy,
    'shared-state-in-async': sharedStateInAsync,
    'state-as-flags': stateAsFlags,
    'stateful-regex': statefulRegex,
    'text-cut': textCut,
    'text-to-number': textToNumber,
  },
};
