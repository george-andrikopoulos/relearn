// What a reader needs and no type shows: the direction of the text, characters that arrive in two parts, a page that
// comes back after a dialog.
import ts from 'typescript';
import { FUNCTION, calleeName, enclosingFunction, hasBase, isAny, parts, rule, services, staticOf, unwrap, variableOf } from './helpers.js';

/** Code that knows ArrowLeft and ArrowRight, and nothing about the direction of the text. */
export const arrowKeysAskDirection = rule('a-layout-follows-the-text-direction',
  { it: 'In Arabic and Hebrew the left arrow means "next". Read the direction from the element, `getComputedStyle(list).direction`, and swap the two keys.', page: '`document.dir` is empty when a parent, a style or the browser set the direction. Read `getComputedStyle(element).direction`.' },
  (context) => {
    const keys = [];
    let asks = false;
    return {
      Literal(node) { if (/^Arrow(Left|Right)$/.test(node.value)) keys.push(node); else if (typeof node.value === 'string' && /\brtl\b/i.test(node.value)) asks = true; },
      Identifier(node) {
        if (/rtl|^(dir|textDirection|writingDirection|inlineDirection)$|bidi|logicalKey/i.test(node.name)) asks = true;
        if (/^Arrow(Left|Right)$/.test(node.name) && node.parent.type === 'Property' && node.parent.key === node) keys.push(node);
      },
      'MemberExpression[object.name="document"][property.name="dir"]'(node) { context.report({ node, messageId: 'page' }); },
      'Program:exit'() { if (!asks && keys.length > 0) context.report({ node: keys[0], messageId: 'it' }); },
    };
  });

const SIDE = /^(margin|padding|border|scrollMargin|scrollPadding)(Left|Right)/;
const CLASS = /^(?:[^\s:]+:)*!?-?(?:[mp][lr]|left|right|border-[lr]|rounded-(?:[lr]|[tb][lr])|scroll-[mp][lr]|text-(?:left|right)|float-(?:left|right)|clear-(?:left|right))(?:-|$)/;

/** `marginLeft` in a style, and `ml-2` in a class. */
export const physicalSide = rule('a-layout-follows-the-text-direction',
  { it: '`{{name}}` stays on its side when the text turns round. Write the start or the end: marginInlineStart, insetInlineEnd; ms-, pe-, start-, end-, text-start.' },
  (context) => {
    const say = (node, name) => { context.report({ node, messageId: 'it', data: { name } }); };
    const classes = (node, text) => { const bad = text.split(/\s+/).find((c) => CLASS.test(c)); if (bad) say(node, bad); };
    return {
      'JSXAttribute[name.name="style"] Property[computed=false]'(node) {
        const name = node.key.name ?? node.key.value;
        if (SIDE.test(name) || (/^(left|right)$/.test(name) && node.value.type === 'Literal')) say(node.key, name);
        else if (name === 'textAlign' && /^(left|right)$/.test(node.value.value)) say(node.value, node.value.value);
      },
      'JSXAttribute[name.name=/^class(Name)?$/] Literal'(node) { if (typeof node.value === 'string') classes(node, node.value); },
      'JSXAttribute[name.name=/^class(Name)?$/] TemplateElement'(node) { classes(node, node.value.cooked ?? ''); },
    };
  });

/** Bytes of a stream made into text one piece at a time: a character that spans two pieces is lost. */
export const chunkDecodedAlone = rule('a-string-is-counted-in-code-units',
  { bytes: 'Two pieces can share one character, and each half becomes \ufffd. Call `setEncoding("utf8")` first, or collect the pieces and decode once.', decoder: 'Pass `{ stream: true }`, or a character that spans two pieces is lost.' },
  (context) => {
    const { checker, typeOf } = services(context);
    const isBytes = (n) => parts(typeOf(n)).some((t) => hasBase(checker, t, 'Uint8Array') || hasBase(checker, t, 'Buffer'));
    const isDecoded = (id) => {
      const up = id.parent;
      if (up.type === 'AssignmentExpression') return up.operator === '+=' && up.right === id;
      if (up.type === 'BinaryExpression') return up.operator === '+' && parts(typeOf(up)).every((t) => (t.flags & ts.TypeFlags.StringLike) !== 0);
      if (up.type === 'TemplateLiteral') return true;
      if (up.type === 'CallExpression') return calleeName(up) === 'String' && up.arguments[0] === id;
      if (up.type !== 'MemberExpression' || up.object !== id || up.parent.type !== 'CallExpression' || up.property.name !== 'toString') return false;
      const as = staticOf(context, up.parent.arguments[0])?.value;
      return as === undefined || /^utf-?(8|16le)$/i.test(String(as));
    };
    /** Is what this makes kept beside earlier pieces? A log line of one piece loses nothing that matters. */
    function isCollected(id) {
      for (let n = id.parent, from = id; n && !FUNCTION.test(n.type); from = n, n = n.parent) {
        if (n.type === 'AssignmentExpression') return n.operator === '+=' && n.right === from;
        if (n.type === 'CallExpression' && calleeName(n) === 'push' && n.arguments.includes(from)) return true;
        if (n.type === 'ExpressionStatement') return false;
      }
      return false;
    }
    const uses = (scopeOf, name) => (context.sourceCode.getDeclaredVariables(scopeOf).find((v) => v.name === name)?.references ?? []).map((r) => r.identifier);
    const isEncoded = (from) => { const root = context.sourceCode.getText(from); return context.sourceCode.text.includes(`${root}.setEncoding(`) || /\.setEncoding\(|encoding/.test(root); };
    return {
      'CallExpression[callee.property.name=/^(on|addListener)$/][arguments.0.value="data"]'(node) {
        const cb = node.arguments[1];
        if (!cb || !FUNCTION.test(cb.type) || cb.params[0]?.type !== 'Identifier' || isEncoded(node.callee.object)) return;
        const type = typeOf(cb.params[0]);
        if (!isAny(type) && !isBytes(cb.params[0])) return;
        const bad = uses(cb, cb.params[0].name).find((id) => isDecoded(id) && isCollected(id));
        if (bad) context.report({ node: bad, messageId: 'bytes' });
      },
      'ForOfStatement[await=true]'(node) {
        const d = node.left.type === 'VariableDeclaration' ? node.left.declarations[0] : null;
        if (d?.id.type !== 'Identifier' || isEncoded(node.right) || !(isBytes(d.id) || isAny(typeOf(d.id)))) return;
        const bad = uses(d, d.id.name).find((id) => isDecoded(id) && isCollected(id));
        if (bad) context.report({ node: bad, messageId: 'bytes' });
      },
      'CallExpression[callee.property.name="decode"][arguments.length=1]'(node) {
        const given = unwrap(node.arguments[0]);
        if (!parts(typeOf(node.callee.object)).some((t) => t.getSymbol()?.getName() === 'TextDecoder') || given.type !== 'Identifier') return;
        const def = variableOf(context, given)?.defs[0]?.node;
        const isPiece = def?.type === 'VariableDeclarator' && (def.parent.parent?.type === 'ForOfStatement' && def.parent.parent.await || (def.id.type === 'ObjectPattern' && /\.read\(/.test(context.sourceCode.getText(def.init ?? def.id))));
        if (isPiece && enclosingFunction(node) !== undefined) context.report({ node, messageId: 'decoder' });
      },
    };
  });

const HIDES = /^(inert|aria-hidden)$/;

/** `inert` and `aria-hidden` switched while the page runs: where is the focus, and who takes the mark off? */
export const hiddenByHand = rule('focus-moves-out-before-a-part-is-hidden',
  { it: 'Whoever hides a part must move the focus out first, count the layers, and undo it on every way out. Use `<dialog>` with showModal(), or `openLayer` in lib/layer.ts.' },
  (context) => {
    /** A mark on an element that this function has just made is a decoration, and nothing in it has the focus. */
    const isNew = (node) => { const init = variableOf(context, unwrap(node))?.defs[0]?.node.init; return init?.type === 'CallExpression' && /^(createElement(NS)?|cloneNode)$/.test(calleeName(init)); };
    const say = (node, element) => { if (!element || !isNew(element)) context.report({ node, messageId: 'it' }); };
    return {
      'AssignmentExpression[left.property.name=/^(inert|ariaHidden)$/]'(node) { say(node, node.left.object); },
      'CallExpression[callee.property.name=/^(setAttribute|toggleAttribute)$/]'(node) {
        if (HIDES.test(String(staticOf(context, node.arguments[0])?.value)) && staticOf(context, node.arguments[1])?.value !== 'false') say(node, node.callee.object);
      },
      'JSXAttribute[value.type="JSXExpressionContainer"]'(node) {
        if (HIDES.test(node.name.name) && !staticOf(context, node.value.expression)) context.report({ node, messageId: 'it' });
      },
    };
  });
