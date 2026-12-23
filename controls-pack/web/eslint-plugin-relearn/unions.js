// What a type says to the people who use it: undefined that fits, defaults that survive, unions that keep their members.
import ts from 'typescript';
import { parts, rule, services, staticOf, unwrap } from './helpers.js';

const OPTIONS = /(options|opts|props|config|configuration|params|parameters|settings|init|args|overrides)$/i;
const ABSENT = ts.TypeFlags.Undefined | ts.TypeFlags.Any | ts.TypeFlags.Unknown;

/** `timeout?: number` in options that others fill in: whether undefined fits depends on a flag of the caller's project. */
const optional = rule('an-optional-property-says-if-undefined-fits',
  { it: 'A caller with exactOptionalPropertyTypes cannot pass undefined for `{{name}}`. Write `{{name}}?: .. | undefined`, or say in a comment that missing and undefined differ.' },
  (context) => {
    const { checker, tsNode, typeOf } = services(context);
    const isExported = (node) => /^Export(Named|Default)Declaration$/.test(node.parent.type)
      || context.sourceCode.ast.body.some((s) => s.type === 'ExportNamedDeclaration' && !s.source && s.specifiers.some((x) => x.local.name === node.id?.name));
    /** The function, or the class of the method, that another file can call. */
    function isPublicCallable(fn) {
      if (fn.type === 'FunctionDeclaration' || fn.type === 'TSDeclareFunction') return isExported(fn);
      const member = fn.parent;
      if (member.type === 'MethodDefinition') return !/^(private|protected)$/.test(member.accessibility ?? '') && member.key.type !== 'PrivateIdentifier' && isExported(member.parent.parent);
      return member.type === 'VariableDeclarator' && isExported({ parent: member.parent.parent, id: member.id });
    }
    function isPublicInput(member) {
      let n = member.parent;
      for (; n; n = n.parent) {
        if (n.type === 'TSInterfaceDeclaration' || n.type === 'TSTypeAliasDeclaration') return OPTIONS.test(n.id.name) && isExported(n);
        if (/^(TSFunctionType|TSMethodSignature|TSConditionalType|TSTypeParameter)$/.test(n.type)) return false;
        if (/^(FunctionDeclaration|TSDeclareFunction|FunctionExpression|ArrowFunctionExpression|TSEmptyBodyFunctionExpression)$/.test(n.type)) return n.returnType?.range[0] > member.range[0] && isPublicCallable(n);
        if (n.type === 'BlockStatement') return false;
      }
      return false;
    }
    const { sourceCode } = context;
    function report(node) {
      const written = node.typeAnnotation?.typeAnnotation;
      const name = sourceCode.getText(node.key);
      if (name.startsWith('_')) return; // not for the caller
      const needsParens = /^TS(Function|Constructor|Conditional|Infer)Type$/.test(written?.type ?? '');
      context.report({ node: node.key, messageId: 'it', data: { name }, fix: node.type === 'TSMethodSignature' ? undefined : (f) => [...(needsParens ? [f.insertTextBefore(written, '(')] : []), f.insertTextAfter(written, needsParens ? ') | undefined' : ' | undefined')] });
    }
    return {
      'TSPropertySignature[optional=true]'(node) {
        const written = node.typeAnnotation?.typeAnnotation;
        if (!written || !isPublicInput(node)) return;
        const type = checker.getTypeFromTypeNode(tsNode(written));
        if (!parts(type).some((t) => (t.flags & (ABSENT | ts.TypeFlags.Never)) !== 0) && (typeOf(written).flags & ts.TypeFlags.TypeParameter) === 0) report(node);
      },
      /** `onDone?(): void`: a method cannot say `| undefined`, a property that holds a function can. */
      'TSMethodSignature[optional=true]'(node) { if (isPublicInput(node)) report(node); },
    };
  });

export const optionalTakesUndefined = { ...optional, meta: { ...optional.meta, fixable: 'code' } };

/** `{ ...defaults, ...options }`: an option that is there and undefined replaces its default. */
export const defaultsBySpread = rule('an-optional-property-says-if-undefined-fits',
  { it: '`{{name}}` can be given as undefined, and then it replaces the default. Take the options apart: `const { {{name}} = .. } = options`.' },
  (context) => {
    const { checker, typeOf } = services(context);
    const exact = context.sourceCode.parserServices.program.getCompilerOptions().exactOptionalPropertyTypes === true;
    /** Under the flag a property that may be missing has its own kind of undefined, which nobody can pass. */
    const maybeUndefined = (p) => parts(checker.getTypeOfSymbol(p)).some((t) => (t.flags & ts.TypeFlags.Undefined) !== 0 && (!exact || t === checker.getUndefinedType()));
    const isDefaults = (node) => /default/i.test(context.sourceCode.getText(node));
    return {
      ObjectExpression(node) {
        const spreads = node.properties.filter((p) => p.type === 'SpreadElement');
        const first = spreads.find((s) => isDefaults(s.argument));
        if (!first || node.properties[0] !== first) return;
        const known = new Map(checker.getPropertiesOfType(typeOf(first.argument)).map((p) => [p.name, p]));
        for (const s of spreads.slice(spreads.indexOf(first) + 1)) {
          const given = unwrap(s.argument);
          if (given.type === 'ObjectExpression' || isDefaults(given)) continue;
          const lost = checker.getPropertiesOfType(checker.getNonNullableType(typeOf(given))).find((p) => known.has(p.name) && maybeUndefined(p) && !maybeUndefined(known.get(p.name)));
          if (lost) context.report({ node: s, messageId: 'it', data: { name: lost.name } });
        }
      },
    };
  });

/** `Omit<A | B, K>`: one object with the common properties, and no longer A or B. */
export const flattenedUnion = rule('a-type-over-a-union-says-if-it-distributes',
  { it: '`{{fn}}` sees this union of {{n}} as one object and keeps only what all have in common. Use Distributive{{fn}} (lib/union.ts).' },
  (context) => {
    const { checker, typeOf } = services(context);
    const keys = (t) => checker.getPropertiesOfType(t).map((p) => p.name).sort().join(' ');
    /** Do the members differ in their names, or in a literal that tells them apart? */
    function isWorthKeeping(members) {
      if (new Set(members.map(keys)).size > 1) return true;
      return checker.getPropertiesOfType(members[0]).some(({ name }) => {
        const types = members.map((m) => checker.getTypeOfSymbol(checker.getPropertyOfType(m, name)));
        return types.every((t) => parts(t).every((u) => (u.flags & (ts.TypeFlags.Literal | ts.TypeFlags.Undefined | ts.TypeFlags.Null)) !== 0)) && new Set(types).size > 1;
      });
    }
    function check(node, name) {
      const args = node.typeArguments?.params;
      if (!/^(Omit|Pick)$/.test(name) || args?.length !== 2) return;
      let type = typeOf(args[0]);
      if ((type.flags & ts.TypeFlags.TypeParameter) !== 0) type = checker.getBaseConstraintOfType(type) ?? type;
      if (!type.isUnion()) return;
      const members = type.types.filter((t) => (t.flags & (ts.TypeFlags.Object | ts.TypeFlags.Intersection)) !== 0);
      if (members.length > 1 && isWorthKeeping(members)) context.report({ node, messageId: 'it', data: { fn: name, n: String(members.length) } });
    }
    return {
      TSTypeReference(node) { check(node, node.typeName.name); },
      TSInterfaceHeritage(node) { check(node, node.expression.name); },
    };
  });

const LIMIT = /(max|limit)/i;

/** A limit on `length`: it counts UTF-16 units, which neither a person nor most databases do. */
export const textLimit = rule('a-string-is-counted-in-code-units',
  {
    count: 'This limit counts UTF-16 units: an emoji is two or more. Say what it counts: `characters(text).length` or `byteLength(text)` (lib/text.ts).',
    cut: 'This can cut a character in two. Use `characters(text).slice(0, max).join("")` or `truncate` (lib/text.ts).',
  },
  (context) => {
    const { typeOf } = services(context);
    const isText = (n) => parts(typeOf(n)).some((t) => (t.flags & ts.TypeFlags.String) !== 0);
    const isLimit = (n) => { const e = unwrap(n); return LIMIT.test(e?.type === 'Identifier' ? e.name : e?.type === 'MemberExpression' && !e.computed ? e.property.name : ''); };
    const isLength = (n) => { const e = unwrap(n); return e?.type === 'MemberExpression' && e.property.name === 'length' && isText(e.object); };
    return {
      'BinaryExpression[operator=/^[<>]=?$/]'(node) { if ((isLength(node.left) && isLimit(node.right)) || (isLimit(node.left) && isLength(node.right))) context.report({ node, messageId: 'count' }); },
      'CallExpression[callee.type="MemberExpression"][callee.property.name=/^(slice|substring|substr)$/][arguments.length=2]'(node) {
        if (staticOf(context, node.arguments[0])?.value === 0 && isLimit(node.arguments[1]) && isText(node.callee.object)) context.report({ node, messageId: 'cut' });
      },
    };
  });
