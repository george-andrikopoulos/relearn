// Text, numbers, dates, patterns and objects that are not what they look like.
import { calleeName, isAny, isAnyOrUnknown, isOpenString, isStringish, parts, rootOf, rule, services, staticOf, symbolName, unwrap, variableOf } from './helpers.js';
import ts from 'typescript';

const DAY = 86_400_000;

/** Every way of making an instant from text or parts whose zone is not written, and days counted in ms. */
export const dateNamesItsZone = rule('a-date-string-says-its-zone',
  {
    text: 'Which zone this text means depends on its shape and on the machine. Use `instant(text)` (lib/instant.ts), which refuses text with no offset.',
    parts: 'The month counts from 0 and the zone is the machine\'s. Write an ISO text with an offset.',
    day: 'A day is not always 86,400,000 ms where clocks change. Step the calendar (`Temporal`, a date library), or write hours if a duration is meant.',
    field: '`{{name}}` answers in the zone of the machine. Use the UTC form, or a formatter that names its `timeZone`.',
  },
  (context) => {
    const { checker, typeOf } = services(context);
    const isDate = (n) => parts(checker.getNonNullableType(typeOf(n))).some((t) => t.getSymbol()?.getName() === 'Date');
    const isInstant = (n) => isDate(n) || (n.type === 'CallExpression' && /(\.(getTime|valueOf)|^Date\.(now|parse))$/.test(context.sourceCode.getText(n.callee)));
    function isUnzoned(arg) {
      if (!arg || arg.type === 'SpreadElement') return false;
      const text = staticOf(context, arg)?.value;
      if (typeof text === 'string') return !/T.*(Z|[+-]\d\d:?\d\d)$/.test(text);
      return isOpenString(typeOf(arg)) || isAny(typeOf(arg));
    }
    function isWholeDays(n) {
      const v = staticOf(context, n)?.value;
      if (typeof v === 'number') return v !== 0 && Math.abs(v) % DAY === 0;
      return n.type === 'BinaryExpression' && n.operator === '*' && (isWholeDays(n.left) || isWholeDays(n.right));
    }
    const field = (node) => { context.report({ node, messageId: 'field', data: { name: node.callee.property.name } }); };
    return {
      'NewExpression[callee.name="Date"]'(node) {
        if (node.arguments.length > 1) context.report({ node, messageId: 'parts' });
        else if (isUnzoned(node.arguments[0])) context.report({ node, messageId: 'text' });
      },
      'CallExpression[callee.object.name="Date"][callee.property.name="parse"]'(node) { if (isUnzoned(node.arguments[0])) context.report({ node, messageId: 'text' }); },
      'BinaryExpression[operator=/^[+-]$/]'(node) {
        if ((isInstant(node.left) && isWholeDays(node.right)) || (isInstant(node.right) && isWholeDays(node.left))) context.report({ node, messageId: 'day' });
      },
      'CallExpression[callee.property.name=/^(get|set)(Date|Day|Month|FullYear|Hours)$/]'(node) { if (isDate(node.callee.object)) field(node); },
      'CallExpression[callee.property.name=/^toLocale(Date|Time)?String$/]'(node) {
        const o = node.arguments[1];
        const names = o !== undefined && (o.type !== 'ObjectExpression' || o.properties.some((p) => p.type === 'SpreadElement' || p.key.name === 'timeZone'));
        if (!names && isDate(node.callee.object)) field(node);
      },
    };
  });

/** A plain object read, written or asked (`in`) with a key that can be any text. */
export const dictionaryIsAMap = rule('a-dictionary-is-a-map',
  { it: 'A plain object holds `constructor` and `__proto__` before you store anything, and this key can be any text. Use a Map.' },
  (context) => {
    const { checker, typeOf } = services(context);
    const isPlain = (node) => parts(checker.getNonNullableType(typeOf(node))).some((t) => isAny(t) || (!checker.isArrayType(t) && !checker.isTupleType(t)
      && (t.flags & (ts.TypeFlags.Object | ts.TypeFlags.Intersection | ts.TypeFlags.NonPrimitive)) !== 0));
    const text = (n) => context.sourceCode.getText(n);
    /** `for (const k of Object.keys(o)) o[k]`: the key is one that `o` itself holds. */
    function isOwnKey(key, object) {
      const loop = variableOf(context, key)?.defs[0]?.node.parent?.parent;
      const from = loop?.type === 'ForOfStatement' ? unwrap(loop.right) : undefined;
      return from?.type === 'CallExpression' && /^Object\.(keys|entries)$/.test(text(from.callee)) && from.arguments[0] !== undefined && text(from.arguments[0]) === text(object);
    }
    /** `const o = Object.create(null)`: an object that inherits nothing. */
    const isBare = (object) => { const init = variableOf(context, unwrap(object))?.defs[0]?.node.init; return init !== undefined && init !== null && /^Object\.create\(null\)/.test(text(unwrap(init))); };
    function check(node, key, object) {
      if (staticOf(context, key) !== null || !isOpenString(typeOf(key)) || !isPlain(object)) return;
      if (isBare(object) || isOwnKey(key, object)) return;
      // `USER_${name}`: no property of Object.prototype begins like that.
      if (key.type === 'TemplateLiteral' && key.quasis[0].value.raw.length > 2) return;
      context.report({ node, messageId: 'it' });
    }
    return {
      // Only where the object is filled: a read is reported on every table of settings, and most of those keys are the program's own.
      ':matches(AssignmentExpression > MemberExpression.left, UpdateExpression > MemberExpression, UnaryExpression[operator="delete"] > MemberExpression)[computed=true]'(node) { check(node, node.property, node.object); },
      "BinaryExpression[operator='in']"(node) { if (node.left.type !== 'PrivateIdentifier') check(node, node.left, node.right); },
    };
  });

const PATTERN_METHODS = /^(matchAll|replaceAll|replace|match|split|search)$/;

/** A pattern with `g` or `y` may stand only where nothing reads the place it stopped at. */
export const statefulRegex = rule('a-global-regex-keeps-its-place',
  { it: 'A pattern with `{{flags}}` remembers where it stopped. Write it where it is used, `s.matchAll(/../g)`, or leave the flag off to ask whether a string matches.' },
  (context) => {
    const isStringArgument = (n) => n.parent.type === 'CallExpression' && n.parent.arguments[0] === n && n.parent.callee.type === 'MemberExpression' && PATTERN_METHODS.test(calleeName(n.parent));
    /** `const re = /../g` that this file gives only to string methods, and does not export: nothing moves its place. */
    function isNeverMoved(node) {
      const d = node.parent;
      if (d.type !== 'VariableDeclarator' || d.id.type !== 'Identifier' || d.parent.kind !== 'const' || d.parent.parent.type === 'ExportNamedDeclaration') return false;
      return context.sourceCode.getDeclaredVariables(d)[0].references.every((r) => r.init || isStringArgument(r.identifier));
    }
    function check(node, flags) {
      if (!/[gy]/.test(flags) || isStringArgument(node) || (!flags.includes('y') && isNeverMoved(node))) return;
      context.report({ node, messageId: 'it', data: { flags } });
    }
    return {
      'Literal[regex]'(node) { check(node, node.regex.flags); },
      ':matches(NewExpression, CallExpression)[callee.name="RegExp"]'(node) {
        if (node.arguments.length < 2) return;
        const flags = staticOf(context, node.arguments[1])?.value;
        check(node, typeof flags === 'string' ? flags : 'g'); // flags that are not written here may hold a g
      },
    };
  });

/** `test` or `exec` on a pattern that came from somewhere else: a parameter, an option, a list. It may hold a g. */
export const givenRegex = rule('a-global-regex-keeps-its-place',
  { it: 'Whoever gave this pattern may have written a `g` or a `y`, and then every second call starts where the last one stopped. Ask `text.search({{name}}) !== -1`, or set `lastIndex = 0` first.' },
  (context) => {
    const { checker, typeOf, tsNode } = services(context);
    const text = (n) => context.sourceCode.getText(n);
    const isRegExp = (n) => parts(checker.getNonNullableType(typeOf(n))).some((t) => t.getSymbol()?.getName() === 'RegExp'
      || (isAny(t) && /(^|[^a-z])(re|rx|regex|regexp)$|Re$|RE$|Reg[Ee]xp?$|(^p|P)attern$/.test(n.type === 'MemberExpression' ? n.property.name ?? '' : n.name ?? '')));
    /** Is the pattern itself written here? `stateful-regex` then reads its flags. */
    function isMadeHere(node) {
      const n = unwrap(node);
      if (!n || n.regex || n.type === 'CallExpression' || n.type === 'NewExpression') return true;
      if (n.type === 'ConditionalExpression') return isMadeHere(n.consequent) && isMadeHere(n.alternate);
      if (n.type === 'LogicalExpression') return isMadeHere(n.left) && isMadeHere(n.right);
      const def = variableOf(context, n)?.defs[0];
      if (def?.type === 'ImportBinding') return true;
      if (def?.type === 'Variable' && def.node.id.type === 'Identifier' && def.node.init) return isMadeHere(def.node.init);
      if (n.type !== 'MemberExpression') return false;
      const at = checker.getSymbolAtLocation(tsNode(n.computed ? n : n.property))?.valueDeclaration;
      return at?.initializer !== undefined && ts.isRegularExpressionLiteral(at.initializer);
    }
    /** `re.lastIndex = 0` in the same function. */
    function isReset(node, name) {
      let f = node; while (f.parent && !/Function/.test(f.type)) f = f.parent;
      return text(f).includes(`${name}.lastIndex = 0`);
    }
    return {
      'CallExpression[callee.type="MemberExpression"][callee.computed=false][callee.property.name=/^(test|exec)$/][arguments.length=1]'(node) {
        const on = node.callee.object; const name = text(on);
        if (isRegExp(on) && !isMadeHere(on) && !isReset(node, name)) context.report({ node, messageId: 'it', data: { name } });
      },
    };
  });

/** A pattern made from anything that is not written in the source, the hidden ways included. */
export const patternFromText = rule('a-regex-can-take-exponential-time',
  { it: 'This text becomes a pattern, so whoever wrote it chooses how long the match runs. Use `includes`, `startsWith` or `replaceAll(text, ..)`.' },
  (context) => {
    const { typeOf } = services(context);
    const isWritten = (n) => n.regex !== undefined;
    const isFixed = (n) => staticOf(context, n) !== null;
    return {
      // `new RegExp("..")` is reported too: the lints that judge a pattern read literals only.
      ':matches(NewExpression, CallExpression):matches([callee.name="RegExp"], [callee.property.name="RegExp"])'(node) {
        if (node.arguments[0] && !isWritten(node.arguments[0])) context.report({ node, messageId: 'it' });
      },
      'CallExpression[callee.property.name=/^(match|matchAll|search)$/]'(node) {
        const [pattern] = node.arguments;
        if (pattern && !isFixed(pattern) && isStringish(typeOf(pattern)) && isStringish(typeOf(node.callee.object))) context.report({ node, messageId: 'it' });
      },
    };
  });

/** Text turned into a number by anything but the function that refuses what is not a number. */
export const textToNumber = rule('a-number-is-not-an-integer',
  { it: '`{{how}}` turns "" into 0, "12px" into 12, or a long id into its neighbour. Use `int(text)` or `decimal(text)` (lib/int.ts).' },
  (context) => {
    const { typeOf } = services(context);
    const isText = (n) => n !== undefined && staticOf(context, n) === null && parts(typeOf(n)).some((t) => isAnyOrUnknown(t) || (t.flags & ts.TypeFlags.StringLike) !== 0);
    const report = (node, how) => { context.report({ node, messageId: 'it', data: { how } }); };
    return {
      'CallExpression[callee.name="Number"]'(node) { if (isText(node.arguments[0])) report(node, 'Number'); },
      'CallExpression:matches([callee.name=/^parse(Int|Float)$/], [callee.object.name="Number"][callee.property.name=/^parse(Int|Float)$/])'(node) { report(node, calleeName(node)); },
      "UnaryExpression[operator='+']"(node) { if (isText(node.argument)) report(node, '+'); },
    };
  });

/** Text cut at a fixed place and shown with an ellipsis, or split into units. */
export const textCut = rule('a-string-is-counted-in-code-units',
  { it: 'This can cut a character in two, and half of an emoji is not text. Use `truncate(text, max)` or `characters(text)` (lib/text.ts).' },
  (context) => {
    const { typeOf } = services(context);
    const isCut = (n) => { const c = unwrap(n); return c?.type === 'CallExpression' && c.callee.type === 'MemberExpression' && /^(slice|substring|substr)$/.test(calleeName(c)) && isStringish(typeOf(c.callee.object)); };
    const isDots = (s) => typeof s === 'string' && /^\s*(\u2026|\.\.\.)/.test(s);
    return {
      "BinaryExpression[operator='+']"(node) { if (isDots(staticOf(context, node.right)?.value) && isCut(node.left)) context.report({ node, messageId: 'it' }); },
      TemplateLiteral(node) { node.expressions.forEach((e, i) => { if (isDots(node.quasis[i + 1].value.cooked) && isCut(e)) context.report({ node: e, messageId: 'it' }); }); },
      'CallExpression[callee.property.name="split"][arguments.0.value=""]'(node) { if (isStringish(typeOf(node.callee.object))) context.report({ node, messageId: 'it' }); },
    };
  });

const MUTATORS = /^(push|pop|shift|unshift|splice|sort|reverse|fill|copyWithin|set|add|delete|clear)$/;
const MUTABLE = /^(Array|Map|Set|WeakMap|WeakSet)$/;

/** `xs.push(..)` on a parameter, and a write below the first level of a shallow copy. */
export const sharedAfterCopy = rule('readonly-is-a-compile-time-promise',
  {
    param: '`{{name}}` belongs to the caller, and `{{method}}` changes it. Return a new value.',
    copy: '`{{name}}` is a copy one level deep, so this changes the original too. Copy along the path, or use structuredClone.',
  },
  (context) => {
    const { checker, typeOf } = services(context);
    const isShallowCopy = (init) => (init?.type === 'ObjectExpression' && init.properties.some((p) => p.type === 'SpreadElement'))
      || (init?.type === 'ArrayExpression' && init.elements.some((e) => e?.type === 'SpreadElement'))
      || (init?.type === 'CallExpression' && ((calleeName(init) === 'slice' && init.arguments.length === 0) || (calleeName(init) === 'assign' && init.callee.object?.name === 'Object')));
    function firstStep(node) {
      let step = null;
      for (let n = unwrap(node); n?.type === 'MemberExpression'; n = unwrap(n.object)) step = n.computed ? null : n.property.name;
      return step;
    }
    /** Did the literal give this field a value of its own, after the spread? */
    const isFresh = (init, step) => init.type === 'ObjectExpression' && init.properties.slice(init.properties.findLastIndex((p) => p.type === 'SpreadElement') + 1).some((p) => (p.key?.name ?? p.key?.value) === step);
    const isAccumulator = (fn) => fn.parent.type === 'CallExpression' && /^reduce(Right)?$/.test(calleeName(fn.parent));
    function check(node, target, belowCopy, method, isArray) {
      const { root, depth } = rootOf(target);
      const def = variableOf(context, root)?.defs[0];
      if (method && isArray && def?.type === 'Parameter' && depth === 0 && !isAccumulator(def.node)) { context.report({ node, messageId: 'param', data: { name: root.name, method } }); return; }
      const init = def?.type === 'Variable' ? def.node.init : undefined;
      if (isShallowCopy(init) && depth >= belowCopy && !isFresh(init, firstStep(target))) context.report({ node, messageId: 'copy', data: { name: root.name } });
    }
    return {
      'CallExpression[callee.type="MemberExpression"][callee.computed=false]'(node) {
        const method = calleeName(node);
        if (!MUTATORS.test(method)) return;
        const type = checker.getNonNullableType(typeOf(node.callee.object));
        if (parts(type).some((t) => MUTABLE.test(t.getSymbol()?.getName() ?? ''))) check(node, node.callee.object, 1, method, parts(type).some((t) => checker.isArrayType(t)));
      },
      'AssignmentExpression[left.type="MemberExpression"]'(node) { check(node, node.left, 2); },
      "UnaryExpression[operator='delete'][argument.type='MemberExpression']"(node) { check(node, node.argument, 2); },
    };
  });
