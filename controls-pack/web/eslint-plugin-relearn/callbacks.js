// Functions given to other code: what they receive, when they throw, and who takes them off again.
import ts from 'typescript';
import { FUNCTION, calleeName, enclosingFunction, hasBase, parts, rule, services, staticOf, symbolName, unwrap, variableOf } from './helpers.js';

/** A function passed by name whose optional (or rest) parameter the caller would fill. */
export const bareCallback = rule('a-callback-receives-more-than-you-named',
  { it: '`{{fn}}` has an optional parameter `{{param}}`, and this caller sends it a value. Write an arrow that passes what you mean.' },
  (context) => {
    const { checker, typeOf, tsNode } = services(context);
    const isReference = (n) => n?.type === 'Identifier' || n?.type === 'MemberExpression';
    const isRest = (s) => { const d = s.parameters.at(-1)?.valueDeclaration; return d !== undefined && ts.isParameter(d) && d.dotDotDotToken !== undefined; };

    /** How many arguments the callback will be sent, or null where that cannot be known. */
    function sent(target, isEventApi) {
      for (const s of parts(checker.getNonNullableType(target)).flatMap((t) => t.getCallSignatures())) {
        if (!isRest(s)) return { count: s.parameters.length, first: s.parameters[0] };
        if (isEventApi) return { count: Infinity, first: undefined };
      }
      return null;
    }
    /** The first parameter that would be filled by accident, or undefined. */
    function filledByAccident(signature, got) {
      return signature.parameters.find((p, i) => {
        const d = p.valueDeclaration;
        if (i >= got.count || !d || !(ts.isParameter(d) || ts.isJSDocParameterTag(d))) return false;
        const rest = d.dotDotDotToken !== undefined;
        if (rest && got.count === Infinity) return false; // a listener that takes whatever comes
        if (!rest && d.questionToken === undefined && d.initializer === undefined && !checker.isOptionalParameter?.(d)) return false;
        if (i > 0 || (rest && got.count > 1)) return true;
        // The first argument is the point of passing the function -- except an event, which nobody asked for.
        return got.first !== undefined && /Event$/.test(symbolName(checker.getTypeOfSymbol(got.first)));
      });
    }
    function check(node, target, isEventApi) {
      const got = target && sent(target, isEventApi);
      const signatures = typeOf(node).getCallSignatures();
      if (!got || signatures.length === 0) return;
      const filled = signatures.map((s) => filledByAccident(s, got));
      if (filled.includes(undefined)) return; // one overload takes exactly what is sent
      context.report({ node, messageId: 'it', data: { fn: context.sourceCode.getText(node), param: filled[0].getName() } });
    }
    return {
      'CallExpression, NewExpression'(node) {
        if (!node.arguments.some(isReference)) return;
        const parameters = checker.getResolvedSignature(tsNode(node))?.parameters ?? [];
        node.arguments.forEach((arg, i) => {
          if (!isReference(arg) || !parameters[i]) return;
          const isEventApi = i === 1 && /^(on|once|addListener|prependListener|addEventListener)$/.test(calleeName(node));
          const target = checker.getTypeOfSymbolAtLocation(parameters[i], tsNode(node));
          if (target !== typeOf(arg)) check(arg, target, isEventApi); // `T` that became this very function calls nothing
        });
      },
      'JSXAttribute > JSXExpressionContainer'(node) {
        if (isReference(node.expression)) check(node.expression, checker.getContextualType(tsNode(node.expression)), false);
      },
    };
  });

const GIVEN = /^(?!(add|remove|set|register|get|create|make|has)[A-Z])(on[A-Z]\w*|(\w*[a-z])?([hH]andler|[cC]allback|[lL]istener)|cb)$/;

/** `onX(..)`, `handler(..)`, `callback(..)` called outside a `try` with your own steps still to come. */
export const callbackLast = rule('a-callback-you-were-given-can-throw',
  { it: '`{{fn}}` is not yours and can throw: your lines after it would not run. Do them first, or make it with `guard` (lib/guard.ts).' },
  (context) => {
    const { checker, tsNode } = services(context);
    /** `table.onDelete('CASCADE')`: a method that every such object has is part of a package, not a handler somebody handed over. */
    function isMethod(property) {
      const symbol = checker.getSymbolAtLocation(tsNode(property));
      return symbol !== undefined && (symbol.flags & ts.SymbolFlags.Method) !== 0 && (symbol.flags & ts.SymbolFlags.Optional) === 0;
    }
    function isGiven(callee) {
      const c = unwrap(callee);
      if (c?.type === 'MemberExpression') return !c.computed && GIVEN.test(c.property.name) && !isMethod(c.property);
      if (c?.type !== 'Identifier') return false;
      const def = variableOf(context, c)?.defs[0];
      if (def?.type === 'Variable' && def.parent.parent?.type === 'ForOfStatement') return GIVEN.test(c.name) || c.name === 'fn';
      return GIVEN.test(c.name) && (def?.type === 'Parameter' || (def?.type === 'Variable' && def.node.id.type === 'ObjectPattern'));
    }
    const isStep = (s) => !/^(ReturnStatement|BreakStatement|ContinueStatement|EmptyStatement|FunctionDeclaration)$/.test(s.type) || (s.type === 'ReturnStatement' && s.argument?.type === 'CallExpression');
    const isLoop = (n) => /^(ForOfStatement|ForStatement|ForInStatement|WhileStatement|DoWhileStatement)$/.test(n.type);
    const siblings = (n) => (n.type === 'SwitchCase' ? n.consequent : Array.isArray(n.body) ? n.body : []);
    function check(node) {
      if (!isGiven(node.callee)) return;
      let n = node.parent;
      while (n.type !== 'ExpressionStatement') n = n.parent;
      for (; n.parent && !FUNCTION.test(n.type); n = n.parent) {
        if (n.parent.type === 'TryStatement' && n.parent.block === n) return;
        const after = siblings(n.parent).slice(siblings(n.parent).indexOf(n) + 1);
        if (isLoop(n.parent) || after.some(isStep)) { context.report({ node, messageId: 'it', data: { fn: context.sourceCode.getText(node.callee) } }); return; }
        if (after.length > 0) return; // the block returns: nothing of ours is left
      }
    }
    return {
      'ExpressionStatement > CallExpression': check,
      'ExpressionStatement > ChainExpression > CallExpression': check,
      'ExpressionStatement > AwaitExpression > CallExpression': check,
    };
  });

/** A DOM listener with no signal, or an observer, a subscription or an interval whose handle is dropped. */
export const listenerHasAnOwner = rule('a-listener-is-removed-by-its-owner',
  {
    signal: 'Nothing can remove this listener. Pass the `{ signal }` of its owner, or `{ once: true }`.',
    dropped: 'The handle that would end this is thrown away. Keep it, or give it to the owner\'s `Scope` (lib/scope.ts).',
    ignored: 'Node\'s `on` ignores `{ signal }`. Use `on` from node:events, or the owner\'s `Scope`.',
  },
  (context) => {
    const { checker, typeOf } = services(context);
    const isOwned = (options) => {
      const o = unwrap(options);
      if (o === undefined || o.type === 'Literal') return false;
      if (o.type !== 'ObjectExpression') return typeOf(o).getProperty('signal') !== undefined;
      return o.properties.some((p) => p.type === 'SpreadElement' || p.key.name === 'signal' || (p.key.name === 'once' && p.value.value === true));
    };
    const isFunction = (type) => parts(type).some((t) => t.getCallSignatures().length > 0);
    const textOf = (n) => context.sourceCode.getText(n);
    const removed = new Set();
    const pair = (node) => `${node.callee.type === 'MemberExpression' ? textOf(node.callee.object) : ''}|${textOf(node.arguments[0])}|${textOf(node.arguments[1])}`;
    const added = [];
    function listen(node) {
      if (isOwned(node.arguments[2] ?? node.arguments[3]) || isOwned(node.arguments[3])) return;
      // A helper that answers the function that removes the listener: the caller owns that, unless it drops it.
      if (isFunction(typeOf(node)) && node.parent.type !== 'ExpressionStatement') return;
      added.push(node);
    }
    const dropped = (node) => { if (!(typeOf(node).flags & ts.TypeFlags.Void)) context.report({ node, messageId: 'dropped' }); };
    return {
      'CallExpression[callee.property.name="addEventListener"][arguments.length>1]': listen,
      'CallExpression[callee.name="addEventListener"][arguments.length>1]': listen,
      // The same target, event and named handler are taken off elsewhere in this file.
      'CallExpression[callee.property.name="removeEventListener"][arguments.length>1]'(node) { removed.add(pair(node)); },
      'Program:exit'() { for (const node of added) if (FUNCTION.test(node.arguments[1].type) || !removed.has(pair(node))) context.report({ node, messageId: 'signal' }); },
      'CallExpression[callee.property.name=/^(on|once|addListener)$/][arguments.length=3]'(node) {
        if (typeOf(node.arguments[2]).getProperty('signal') && hasBase(checker, typeOf(node.callee.object), 'EventEmitter')) context.report({ node, messageId: 'ignored' });
      },
      'ExpressionStatement > CallExpression[callee.property.name="subscribe"]': dropped,
      'ExpressionStatement > CallExpression[callee.name="setInterval"]': dropped,
      'MemberExpression[property.name="observe"] > NewExpression.object[callee.name=/Observer$/]'(node) { context.report({ node, messageId: 'dropped' }); },
    };
  });

/** Every key handler goes through `ownKey(handler)`, the one place that looks at the composition. */
export const keysThroughOwnKey = rule('a-key-press-may-belong-to-the-input-method',
  { it: 'While somebody writes Japanese, Chinese or Korean, this key belongs to their input method. Wrap the handler: `ownKey(handler)` (lib/own-key.ts).' },
  (context) => {
    function isWrapped(node) {
      const h = unwrap(node);
      if (h?.type === 'CallExpression') return calleeName(h) === 'ownKey';
      if (h?.type === 'Literal') return true; // null, to take a handler off
      const init = variableOf(context, h)?.defs[0]?.node?.init;
      return init ? isWrapped(init) : false;
    }
    const check = (handler) => { if (handler && !isWrapped(handler)) context.report({ node: handler, messageId: 'it' }); };
    const listen = (node) => { if (/^key(down|up|press)$/.test(String(staticOf(context, node.arguments[0])?.value))) check(node.arguments[1]); };
    return {
      'CallExpression[callee.property.name=/^(addEventListener|on|once|addListener)$/]': listen,
      'CallExpression[callee.name="addEventListener"]': listen,
      'AssignmentExpression[left.property.name=/^onkey(down|up|press)$/]'(node) { check(node.right); },
      // `getProps({ onKeyDown(event) { .. } })`: a handler on its way to an element.
      'ObjectExpression > Property[key.name=/^onKey(Down|Up|Press)(Capture)?$/]'(node) { check(node.value); },
      'JSXAttribute[name.name=/^onKey(Down|Up|Press)(Capture)?$/]'(node) { check(node.value?.expression); },
    };
  });

const MAKERS = /^(create(Read|Write)Stream|createServer|createSecureServer|createSocket|connect|createConnection|spawn|fork|request|get)$/;

/** A stream, socket, server, worker or child process that is made here and has no `error` listener here. */
export const emitterHasErrorListener = rule('an-error-event-needs-a-listener',
  {
    it: 'If this fails, its `error` event is thrown and ends the process. Give it to `pipeline`, call `.on("error", ..)` here, or make it with `owned(.., onError)` (lib/owned.ts).',
    pipe: '`.pipe()` passes data on and not errors. Use `pipeline` from node:stream/promises.',
  },
  (context) => {
    const { checker, typeOf, tsNode } = services(context);
    const isEmitter = (type) => parts(type).some((t) => hasBase(checker, t, 'EventEmitter') && t.getSymbol()?.getName() !== 'EventEmitter');
    const isFromNode = (n) => /@types\/node\//.test(checker.getResolvedSignature(tsNode(n))?.declaration?.getSourceFile().fileName ?? '');
    const isMethodCall = (n) => n.parent.type === 'MemberExpression' && n.parent.object === n && n.parent.parent.type === 'CallExpression' && n.parent.parent.callee === n.parent;
    /** `x.on('a', f).on('error', g)`: any link of the chain. */
    function listens(n) {
      for (let c = n; isMethodCall(c); c = c.parent.parent) {
        if (/^(on|once|addListener)$/.test(c.parent.property.name) && c.parent.parent.arguments[0]?.value === 'error') return true;
      }
      return false;
    }
    const isHandedOver = (n) => n.parent.type === 'CallExpression' && n.parent.arguments.includes(n) && /^(pipeline|owned|finished|compose)$/.test(calleeName(n.parent));
    /** `this.socket = make()`, with `this.socket.on('error', ..)` somewhere in the file. */
    function fieldListens(holder) {
      const field = holder.type === 'PropertyDefinition' ? holder.key.name : holder.type === 'AssignmentExpression' ? (holder.left.property ?? holder.left).name : undefined;
      return field !== undefined && new RegExp(`\\b${RegExp.escape(field)}[?!]?\\s*\\.(on|once|addListener)\\(\\s*['"]error['"]`).test(context.sourceCode.text);
    }
    function check(node) {
      if (isHandedOver(node) || listens(node)) return;
      let made = node;
      while (isMethodCall(made)) made = made.parent.parent;
      const holder = made.parent;
      if (/^(ReturnStatement|ArrowFunctionExpression)$/.test(holder.type)) return; // the caller owns it, and this rule cannot see the caller
      const variable = holder.type === 'VariableDeclarator' ? context.sourceCode.getDeclaredVariables(holder)[0] : undefined;
      if (variable?.references.some((r) => listens(r.identifier) || isHandedOver(r.identifier))) return;
      if (fieldListens(holder)) return;
      context.report({ node, messageId: 'it' });
    }
    return {
      NewExpression(node) { if (isEmitter(typeOf(node))) check(node); },
      CallExpression(node) {
        const name = calleeName(node);
        if (name === 'pipe' && node.arguments.length > 0 && node.callee.type === 'MemberExpression' && isEmitter(typeOf(node.callee.object))) context.report({ node, messageId: 'pipe' });
        else if (MAKERS.test(name) && isEmitter(typeOf(node)) && isFromNode(node)) check(node);
      },
    };
  });

/** A module's own `let`, written inside an async function: two calls can overlap there. */
export const sharedStateInAsync = rule('state-read-before-an-await-is-stale-after-it',
  { it: 'Two calls of this async function can overlap, and `{{name}}` is shared by both. Keep it in a `Shared` (lib/shared.ts), whose `update` cannot contain an await.' },
  (context) => {
    const isShared = (v) => v?.defs[0]?.type === 'Variable' && (v.scope.type === 'module' || v.scope.type === 'global');
    function waits(node, fn) {
      if (node !== fn && FUNCTION.test(node.type)) return false;
      if (node.type === 'AwaitExpression' || (node.type === 'ForOfStatement' && node.await)) return true;
      return (context.sourceCode.visitorKeys[node.type] ?? []).flatMap((k) => node[k]).some((c) => c !== null && c !== undefined && waits(c, fn));
    }
    function check(node, target) {
      const fn = enclosingFunction(node);
      if (fn?.async && isShared(variableOf(context, target)) && waits(fn, fn)) context.report({ node, messageId: 'it', data: { name: target.name } });
    }
    return { AssignmentExpression(node) { check(node, node.left); }, UpdateExpression(node) { check(node, node.argument); } };
  });
