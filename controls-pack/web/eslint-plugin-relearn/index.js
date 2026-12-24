// ESLint rules for mistakes that no published plugin reports. Each names the relearn rule it holds.
// Most of them read types, so a project needs `parserOptions.projectService` (eslint.config.js sets it).
// A rule that cannot read types throws; it never passes quietly.
import { bareCallback, callbackLast, emitterHasErrorListener, keysThroughOwnKey, listenerHasAnOwner, sharedStateInAsync } from './callbacks.js';
import { arrowKeysAskDirection, chunkDecodedAlone, hiddenByHand, physicalSide } from './people.js';
import { addressIsSafe, causeKept, claimedType, mixedBrands, primitiveAlias, stateAsFlags } from './types.js';
import { defaultsBySpread, flattenedUnion, optionalTakesUndefined, textLimit } from './unions.js';
import { dateNamesItsZone, dictionaryIsAMap, givenRegex, patternFromText, sharedAfterCopy, statefulRegex, textCut, textToNumber } from './values.js';

export default {
  meta: { name: 'relearn', version: '1.0.0' },
  rules: {
    'address-is-safe': addressIsSafe,
    'arrow-keys-ask-direction': arrowKeysAskDirection,
    'bare-callback': bareCallback,
    'callback-last': callbackLast,
    'cause-kept': causeKept,
    'chunk-decoded-alone': chunkDecodedAlone,
    'claimed-type': claimedType,
    'date-names-its-zone': dateNamesItsZone,
    'defaults-by-spread': defaultsBySpread,
    'dictionary-is-a-map': dictionaryIsAMap,
    'emitter-has-error-listener': emitterHasErrorListener,
    'flattened-union': flattenedUnion,
    'given-regex': givenRegex,
    'hidden-by-hand': hiddenByHand,
    'keys-through-own-key': keysThroughOwnKey,
    'listener-has-an-owner': listenerHasAnOwner,
    'mixed-brands': mixedBrands,
    'optional-takes-undefined': optionalTakesUndefined,
    'pattern-from-text': patternFromText,
    'physical-side': physicalSide,
    'primitive-alias': primitiveAlias,
    'shared-after-copy': sharedAfterCopy,
    'shared-state-in-async': sharedStateInAsync,
    'state-as-flags': stateAsFlags,
    'stateful-regex': statefulRegex,
    'text-cut': textCut,
    'text-limit': textLimit,
    'text-to-number': textToNumber,
  },
};
