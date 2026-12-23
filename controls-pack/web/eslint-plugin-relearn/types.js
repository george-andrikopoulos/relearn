// Claims made to the type checker, and errors and addresses that lose what they carried.
import ts from 'typescript';
import { FUNCTION, calleeName, hasBase, isAny, isAnyOrUnknown, parts, rule, services, staticOf, unwrap } from './helpers.js';

/** An error thrown in place of another that does not carry it: any class, and `.catch` callbacks too. */
export const causeKept = rule('a-caught-value-is-unknown',
  { it: 'This throws away the error that was caught. Pass it on: `{ cause: {{name}} }`.', unnamed: 'This throws away the error that was caught. Name it, `catch (err)`, and pass it as `cause`.' },
  (context) => {
    /** Is the caught value itself an argument, and not only its text? */
    const passesOn = (node, variable) => variable.references.some(({ identifier: id }) => {
      if (id.range[0] < node.range[0] || id.range[1] > node.range[1]) return false;
      return !/^(MemberExpression|TemplateLiteral|BinaryExpression)$/.test(id.parent.type) && calleeName(id.parent) !== 'String';
    });
    return {
      'ThrowStatement > NewExpression'(node) {
        for (let n = node.parent; n; n = n.parent) {
          const isCatchCallback = FUNCTION.test(n.type) && n.parent.type === 'CallExpression' && calleeName(n.parent) === 'catch' && n.parent.arguments[0] === n;
          if (n.type !== 'CatchClause' && !isCatchCallback) { if (FUNCTION.test(n.type)) return; continue; }
          const binding = n.type === 'CatchClause' ? n.param : n.params[0];
          if (!binding) { context.report({ node, messageId: 'unnamed' }); return; }
          const variable = binding.type === 'Identifier' ? context.sourceCode.getDeclaredVariables(n).find((v) => v.name === binding.name) : undefined;
          if (!variable || !passesOn(node, variable)) context.report({ node, messageId: 'it', data: { name: variable?.name ?? 'err' } });
          return;
        }
      },
    };
  });

const ADDRESS = /^(href|xlinkHref|src|action|formAction|srcdoc)$/i;
/** The scheme and the host are written here, so data can only choose a path, a query or a fragment. */
const FIXED_START = /^(https?:\/\/[^/]+\/|\/(?![/\\]|$)|#|\?|mailto:|tel:|data:image\/)/i;

/** An address that a person can click or a page loads, taken from data without `safeUrl`. */
export const addressIsSafe = rule('text-never-becomes-html',
  { it: 'An address is code: `javascript:` runs when it is clicked. Pass it through `safeUrl(text)` (lib/safe-url.ts).' },
  (context) => {
    const { checker, typeOf } = services(context);
    const isElement = (node) => parts(checker.getNonNullableType(typeOf(node))).some((t) => hasBase(checker, t, 'Element') || t.getSymbol()?.getName() === 'Location');
    function startOf(v) {
      if (v.type === 'TemplateLiteral') return v.quasis[0].value.cooked;
      if (v.type !== 'BinaryExpression' || v.operator !== '+') return undefined;
      let left = v;
      while (left.type === 'BinaryExpression') left = left.left;
      return staticOf(context, left)?.value;
    }
    function isSafe(node) {
      const v = unwrap(node);
      if (!v) return true;
      const written = staticOf(context, v);
      if (written) return !/^\s*javascript:/i.test(String(written.value));
      if (v.type === 'ConditionalExpression') return isSafe(v.consequent) && isSafe(v.alternate);
      if (v.type === 'LogicalExpression') return isSafe(v.left) && isSafe(v.right);
      const start = startOf(v);
      if (typeof start === 'string' && FIXED_START.test(start)) return true;
      return parts(typeOf(v)).every((t) => t.isStringLiteral() || (t.flags & (ts.TypeFlags.Undefined | ts.TypeFlags.Null)) !== 0 || /\bSafeUrl\b/.test(checker.typeToString(t)));
    }
    return {
      'AssignmentExpression[left.type="MemberExpression"]'(node) {
        if (ADDRESS.test(node.left.property.name ?? '') && isElement(node.left.object) && !isSafe(node.right)) context.report({ node, messageId: 'it' });
      },
      'CallExpression[callee.property.name="setAttribute"]'(node) { if (ADDRESS.test(String(staticOf(context, node.arguments[0])?.value)) && !isSafe(node.arguments[1])) context.report({ node, messageId: 'it' }); },
      'JSXAttribute[value.type="JSXExpressionContainer"]'(node) {
        if (ADDRESS.test(node.name.name) && /^[a-z]/.test(node.parent.name.name ?? '') && !isSafe(node.value.expression)) context.report({ node, messageId: 'it' });
      },
    };
  });

const FLAG = /^(is|has)?_?(loading|pending|fetching|success|successful|succeeded|ok|failed|error|errored|done|completed?)$/i;
const RESULT = /^(data|results?|errors?|err|errorMessage|value|response|payload|reason)$/i;

/** `{ loading: boolean; error?: ..; data?: .. }`: named states kept as flags beside optional results. */
export const stateAsFlags = rule('a-discriminated-union-ends-in-never',
  { it: '`{{flag}}` and the optional `{{field}}` can disagree. Make one union with a `kind`, where each variant has only its own fields.' },
  (context) => {
    const typeOfMember = (m) => m.typeAnnotation?.typeAnnotation;
    const isAbsent = (m) => m.optional || (typeOfMember(m)?.type === 'TSUnionType' && typeOfMember(m).types.some((t) => /^TS(Null|Undefined)Keyword$/.test(t.type)));
    function check(members) {
      const props = members.filter((m) => m.type === 'TSPropertySignature' && m.key.type === 'Identifier');
      const flag = props.find((m) => FLAG.test(m.key.name) && typeOfMember(m)?.type === 'TSBooleanKeyword');
      const field = props.find((m) => m !== flag && RESULT.test(m.key.name) && isAbsent(m));
      if (flag && field) context.report({ node: flag, messageId: 'it', data: { flag: flag.key.name, field: field.key.name } });
    }
    return { TSInterfaceBody(node) { check(node.body); }, TSTypeLiteral(node) { check(node.members); } };
  });

/** A type argument, or a guard, by which the caller tells the checker what outside data is. */
export const claimedType = rule('a-response-is-unknown-until-parsed',
  {
    it: 'Nothing gives `{{fn}}` this type: it stands only in the result, so it is a claim about data nobody checked. Take `unknown` and parse it.',
    guard: 'A hand-written guard is believed and not checked. Take the type from a schema and call `safeParse`.',
  },
  (context) => {
    const { checker, tsNode, typeOf } = services(context);
    function mentions(root, symbol) {
      if (ts.isIdentifier(root) && checker.getSymbolAtLocation(root) === symbol) return true;
      return ts.forEachChild(root, (n) => mentions(n, symbol) || undefined) === true;
    }
    /** Has the called function a type parameter that no argument can decide? Elements of the own page are not data from outside. */
    function isClaim(node) {
      if (/^(querySelector(All)?|closest|getElementsBy\w+)$/.test(calleeName(node))) return false;
      const d = checker.getResolvedSignature(tsNode(node))?.declaration;
      if (!d?.typeParameters || !d.type || ts.isFunctionTypeNode(d.type)) return false;
      const symbols = d.typeParameters.map((p) => checker.getSymbolAtLocation(p.name));
      const undecided = d.typeParameters.filter((p, i) => mentions(d.type, symbols[i])
        && !d.parameters.some((q) => q.type && mentions(q.type, symbols[i]))
        && !d.typeParameters.some((q) => q !== p && q.constraint && mentions(q.constraint, symbols[i])));
      if (undecided.length === 0) return false;
      if (node.typeArguments) return true;
      // `const u: User = get('x')`: the declared type of the variable is the claim.
      const target = checker.getContextualType(tsNode(node));
      return target !== undefined && !isAnyOrUnknown(target) && undecided.some((p) => d.type.getText() === p.name.text);
    }
    return {
      CallExpression(node) { if (node.arguments.length > 0 && isClaim(node)) context.report({ node, messageId: 'it', data: { fn: context.sourceCode.getText(node.callee).slice(-40) } }); },
      TaggedTemplateExpression(node) { if (node.typeArguments && isClaim(node)) context.report({ node, messageId: 'it', data: { fn: context.sourceCode.getText(node.tag) } }); },
      'TSTypePredicate[typeAnnotation]'(node) {
        if (!node.typeAnnotation || /^TS\w+Keyword$/.test(node.typeAnnotation.typeAnnotation.type)) return;
        const p = node.parent.parent.params?.find((q) => q.type === 'Identifier' && q.name === node.parameterName.name);
        if (p && isAnyOrUnknown(typeOf(p))) context.report({ node, messageId: 'guard' });
      },
    };
  });

const PRIMITIVE = ts.TypeFlags.String | ts.TypeFlags.Number | ts.TypeFlags.BigInt;

/** `type UserId = string`: a second name for the same type, which keeps nothing apart. */
export const primitiveAlias = rule('brand-a-domain-identifier',
  { it: '`{{name}}` is only another name for `{{type}}`: every {{type}} fits it. Make it a brand (lib/brand.ts).' },
  (context) => {
    const { checker, typeOf } = services(context);
    return {
      /** The same mistake in plain JavaScript: `@typedef {string} UserId`. */
      Program() {
        for (const c of context.sourceCode.getAllComments()) {
          const m = /@typedef\s+\{\s*(string|number|bigint)\s*\}\s+(\w+)/.exec(c.value);
          if (m) context.report({ loc: c.loc, messageId: 'it', data: { name: m[2], type: m[1] } });
        }
      },
      TSTypeAliasDeclaration(node) {
        const real = parts(typeOf(node.typeAnnotation)).filter((t) => (t.flags & (ts.TypeFlags.Null | ts.TypeFlags.Undefined)) === 0);
        if (real.length === 1 && (real[0].flags & PRIMITIVE) !== 0) context.report({ node: node.id, messageId: 'it', data: { name: node.id.name, type: checker.typeToString(real[0]) } });
      },
    };
  });

/** Cents plus dollars: two brands in one sum or comparison. */
export const mixedBrands = rule('brand-a-domain-identifier',
  { it: '`{{left}}` and `{{right}}` are different units. Convert one first.' },
  (context) => {
    const { checker, typeOf } = services(context);
    const isBrand = (type) => type.isIntersection() && type.types.some((t) => (t.flags & (ts.TypeFlags.NumberLike | ts.TypeFlags.StringLike | ts.TypeFlags.BigIntLike)) !== 0) && type.types.some((t) => (t.flags & ts.TypeFlags.Object) !== 0);
    return {
      'BinaryExpression[operator=/^(\\+|-|<|>|<=|>=|===|!==)$/]'(node) {
        const [left, right] = [typeOf(node.left), typeOf(node.right)];
        if (isAny(left) || !isBrand(left) || !isBrand(right) || left === right) return;
        context.report({ node, messageId: 'it', data: { left: checker.typeToString(left), right: checker.typeToString(right) } });
      },
    };
  });
