// What the rules share: types, scopes and names.
import ts from 'typescript';
import { findVariable, getStaticValue } from '@eslint-community/eslint-utils';

export const FUNCTION = /^(FunctionDeclaration|FunctionExpression|ArrowFunctionExpression)$/;
const WRAPPER = /^(TSAsExpression|TSNonNullExpression|TSSatisfiesExpression|TSTypeAssertion|ChainExpression|AwaitExpression)$/;

export const rule = (tag, messages, create) => ({ meta: { type: 'problem', schema: [], messages, docs: { description: `[R:${tag}]` } }, create });

/** The type checker, or an error that says what is missing: a rule that reads types must not pass without them. */
export function services(context) {
  const s = context.sourceCode.parserServices;
  if (!s?.program) throw new Error('this rule reads types: set parserOptions.projectService');
  return { checker: s.program.getTypeChecker(), typeOf: (n) => s.getTypeAtLocation(n), tsNode: (n) => s.esTreeNodeToTSNodeMap.get(n) };
}

export const variableOf = (context, id) => (id?.type === 'Identifier' ? findVariable(context.sourceCode.getScope(id), id) : null);
export const staticOf = (context, node) => (node ? getStaticValue(node, context.sourceCode.getScope(node)) : null);

export const parts = (type) => (type.isUnion() ? type.types : [type]);
const has = (type, flags) => (type.flags & flags) !== 0;
export const isAny = (type) => has(type, ts.TypeFlags.Any);
export const isAnyOrUnknown = (type) => has(type, ts.TypeFlags.Any | ts.TypeFlags.Unknown);
/** Can it be any text at all, and not only one of a few literals? */
export const isOpenString = (type) => parts(type).some((t) => has(t, ts.TypeFlags.String | ts.TypeFlags.TemplateLiteral | ts.TypeFlags.StringMapping));
export const isStringish = (type) => parts(type).every((t) => has(t, ts.TypeFlags.StringLike | ts.TypeFlags.Undefined | ts.TypeFlags.Null)) && parts(type).some((t) => has(t, ts.TypeFlags.StringLike));
export const symbolName = (type) => (type.aliasSymbol ?? type.getSymbol())?.getName() ?? '';

/** Is `name` the type, or one of its base classes or interfaces? */
export function hasBase(checker, type, name, seen = new Set()) {
  if (seen.has(type)) return false;
  seen.add(type);
  if (type.getSymbol()?.getName() === name) return true;
  if (type.isUnionOrIntersection()) return type.types.some((t) => hasBase(checker, t, name, seen));
  const target = type.target ?? type;
  if (target !== type && hasBase(checker, target, name, seen)) return true;
  if (!((target.objectFlags ?? 0) & ts.ObjectFlags.ClassOrInterface)) return false;
  return (checker.getBaseTypes(target) ?? []).some((t) => hasBase(checker, t, name, seen));
}

export function enclosingFunction(node) {
  let n = node.parent;
  while (n && !FUNCTION.test(n.type)) n = n.parent;
  return n ?? null;
}

export function unwrap(node) {
  let n = node;
  while (n && WRAPPER.test(n.type)) n = n.expression ?? n.argument;
  return n;
}

/** `a` and 2 for `a.b.c`. */
export function rootOf(node) {
  let n = unwrap(node);
  let depth = 0;
  while (n?.type === 'MemberExpression') { n = unwrap(n.object); depth += 1; }
  return { root: n, depth };
}

/** `f` for `f()`, and for `a.f()`. */
export const calleeName = (node) => (node.callee?.type === 'MemberExpression' ? node.callee.property.name : node.callee?.name) ?? '';
