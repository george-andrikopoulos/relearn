// RuleTester cases for the rules of this plugin: `node --test eslint-plugin-relearn/relearn.test.js`.
// Each rule has code it reports and code that looks alike and is left alone.
import path from 'node:path';
import { describe, it } from 'node:test';
import { RuleTester } from 'eslint';
import tseslint from 'typescript-eslint';
import relearn from './index.js';

RuleTester.describe = describe;
RuleTester.it = it;

const root = path.join(import.meta.dirname, '..');
const tester = new RuleTester({
  languageOptions: {
    parser: tseslint.parser,
    // The code below is given the name of a file that tsconfig.json knows, so it is read with types.
    parserOptions: { projectService: true, tsconfigRootDir: root, ecmaFeatures: { jsx: true } },
  },
});

const CASES = {
  'address-is-safe': {
    hit: ['export function f(a: HTMLAnchorElement, given: string): void { a.href = given; }'],
    clean: ["export function f(a: HTMLAnchorElement): void { a.href = '/help'; }"],
  },
  'bare-callback': {
    hit: ["export const a = ['1', '2'].map(parseInt);"],
    clean: ["export const a = ['1', '2'].map((x) => parseInt(x, 10));", "export const b = ['a'].map(encodeURIComponent);"],
  },
  'callback-last': {
    hit: ['export function f(onDone: () => void, close: () => void): void { onDone(); close(); }', 'export function g(listeners: (() => void)[]): void { for (const listener of listeners) listener(); }'],
    clean: ['export function f(onDone: () => void, close: () => void): void { close(); onDone(); }', "interface C { onDelete(x: string): C } export function g(c: C): void { c.onDelete('a'); c.onDelete('b'); }"],
  },
  'cause-kept': {
    hit: ["export function f(g: () => void): void { try { g(); } catch (e) { throw new Error('no'); } }"],
    clean: ["export function f(g: () => void): void { try { g(); } catch (e) { throw new Error('no', { cause: e }); } }"],
  },
  'claimed-type': {
    hit: ["export const isUser = (x: unknown): x is { id: string } => typeof x === 'object';"],
    clean: ["export const one = (d: Document): Element | null => d.querySelector<HTMLElement>('a');"],
  },
  'date-names-its-zone': {
    hit: ['export const f = (text: string): Date => new Date(text);'],
    clean: ['export const f = (): Date => new Date();'],
  },
  'dictionary-is-a-map': {
    hit: ['export const f = (o: Record<string, number>, key: string): void => { o[key] = 1; };', 'export const g = (o: object, key: string): boolean => key in o;'],
    clean: ['export const f = (o: Map<string, number>, key: string): unknown => o.get(key);', 'export const g = (xs: number[], i: number): unknown => xs[i];'],
  },
  'emitter-has-error-listener': {
    hit: ["import { createReadStream } from 'node:fs'; export function f(): void { const s = createReadStream('a'); s.resume(); }"],
    clean: ["import { createReadStream } from 'node:fs'; export function f(): void { const s = createReadStream('a'); s.on('error', console.error); }"],
  },
  'keys-through-own-key': {
    hit: ["export function f(d: Document, h: () => void): void { d.addEventListener('keydown', h); }", 'export const p = { onKeyDown(): void {} };'],
    clean: ["declare function ownKey(f: () => void): () => void; export function f(d: Document, h: () => void): void { d.addEventListener('keydown', ownKey(h)); }"],
  },
  'listener-has-an-owner': {
    hit: ["export function f(h: () => void): void { window.addEventListener('resize', h); }", "export function g(h: () => void): void { window.addEventListener('resize', h); window.removeEventListener('scroll', h); }"],
    clean: ["export function f(h: () => void, signal: AbortSignal): void { window.addEventListener('resize', h, { signal }); }", "export function g(h: () => void): () => void { window.addEventListener('resize', h); return () => { window.removeEventListener('resize', h); }; }"],
  },
  'mixed-brands': {
    hit: ["type Cents = number & { readonly b: 'c' }; type Euro = number & { readonly b: 'e' }; export const f = (a: Cents, b: Euro): number => a + b;"],
    clean: ["type Cents = number & { readonly b: 'c' }; export const f = (a: Cents, b: Cents): number => a + b;"],
  },
  'pattern-from-text': {
    hit: ['export const f = (text: string): RegExp => new RegExp(text);'],
    clean: ["export const f = (): RegExp => new RegExp(/^a$/u);"],
  },
  'primitive-alias': {
    hit: ['export type UserId = string;', 'export type Cents = number | undefined;'],
    clean: ["export type Colour = 'red' | 'blue';", "export type UserId = string & { readonly b: 'u' };"],
  },
  'shared-after-copy': {
    hit: ['export function f(a: { list: number[] }): unknown { const b = { ...a }; b.list.push(1); return b; }'],
    clean: ['export function f(a: { list: number[] }): unknown { return { ...a, list: [...a.list, 1] }; }'],
  },
  'shared-state-in-async': {
    hit: ['let last = 0; export async function f(g: () => Promise<number>): Promise<void> { last = await g(); } export const h = (): number => last;'],
    clean: ['export async function f(g: () => Promise<number>): Promise<number> { let last = 0; last = await g(); return last; }'],
  },
  'state-as-flags': {
    hit: ['export interface S { isLoading: boolean; error?: string; data?: string }'],
    clean: ["export type S = { kind: 'loading' } | { kind: 'done'; data: string };"],
  },
  'given-regex': {
    hit: [
      'export const f = (re: RegExp, s: string): boolean => re.test(s);',
      'export const f = (o: { deny?: RegExp }, s: string): boolean => o.deny?.test(s) ?? false;',
      'export function f(list: readonly RegExp[], s: string): boolean { for (const re of list) if (re.test(s)) return true; return false; }',
    ],
    clean: [
      'export const f = (s: string): boolean => /a/.test(s);',
      'const O = { deny: /a/ }; export const f = (s: string): boolean => O.deny.test(s);',
      'export const f = (re: RegExp, s: string): boolean => s.search(re) !== -1;',
      'export function f(re: RegExp, s: string): boolean { re.lastIndex = 0; return re.test(s); }',
    ],
  },
  'stateful-regex': {
    hit: ['const RE = /a/g; export const f = (s: string): boolean => RE.test(s);'],
    clean: ["const RE = /a/g; export const f = (s: string): string => s.replaceAll(RE, 'b');"],
  },
  'text-cut': {
    hit: ["export const f = (s: string): string => s.slice(0, 10) + '…';"],
    clean: ['export const f = (s: string): string => s.slice(1);'],
  },
  'text-to-number': {
    hit: ['export const f = (s: string): number => Number(s);'],
    clean: ['export const f = (n: bigint): string => String(n);'],
  },
  'arrow-keys-ask-direction': {
    hit: ["export const f = (key: string): number => (key === 'ArrowLeft' ? -1 : 1);", "export const f = (): string => document.dir;"],
    clean: ["export const f = (key: string, dir: string): boolean => key === (dir === 'ltr' ? 'ArrowLeft' : 'ArrowRight');", "export const f = (key: string): boolean => key === 'ArrowDown';"],
  },
  'chunk-decoded-alone': {
    hit: ["import { createReadStream } from 'node:fs'; export async function f(): Promise<string> { let s = ''; for await (const c of createReadStream('a')) s += c; return s; }"],
    clean: ["import { createReadStream } from 'node:fs'; export function f(): void { createReadStream('a').on('data', (c) => { console.log(c.toString()); }); }"],
  },
  'defaults-by-spread': {
    hit: ['const defaults = { n: 1 }; export const f = (o: { n?: number | undefined }): object => ({ ...defaults, ...o });'],
    clean: ['const defaults = { n: 1 }; export const f = (o: { n: number }): object => ({ ...defaults, ...o });', 'export const f = (style: { n: number }, o: { n?: number | undefined }): object => ({ ...style, ...o });'],
  },
  'flattened-union': {
    hit: ["export type A = Omit<{ k: 'a'; x: 1; id: 1 } | { k: 'b'; y: 1; id: 1 }, 'id'>;"],
    clean: ["export type A = Omit<{ x: 1; id: 1 }, 'id'>;", 'export type A<T, K extends keyof T> = Omit<T, K>;'],
  },
  'hidden-by-hand': {
    hit: ["export const f = (e: HTMLElement): void => { e.inert = true; };", "export const f = (e: Element): void => { e.toggleAttribute('inert'); };"],
    clean: ["export const f = (e: HTMLElement): void => { e.hidden = true; };", "export const f = (e: Element): void => { e.setAttribute('aria-hidden', 'false'); };"],
  },
  'optional-takes-undefined': {
    hit: [{ code: 'export interface Options { n?: number }', output: 'export interface Options { n?: number | undefined }' }, { code: 'export interface Options { f?: () => void }', output: 'export interface Options { f?: (() => void) | undefined }' }],
    clean: ['interface Options { n?: number } export const f = (o: Options): number => o.n ?? 1;', 'export interface User { n?: number }', 'export interface Options { n?: number | undefined; u?: unknown }'],
  },
  'physical-side': {
    hit: ['export const a = <p style={{ paddingRight: 1 }}>1</p>;', 'export const a = <p className={`x left-0`}>1</p>;'],
    clean: ['export const a = <p style={{ paddingTop: 1 }}>1</p>;', 'export const a = <p className="pt-1 leftover">1</p>;'],
  },
  'text-limit': {
    hit: ['export const f = (s: string, max: number): boolean => s.length > max;', 'export const f = (s: string, limit: number): string => s.slice(0, limit);'],
    clean: ['export const f = (s: string[], max: number): boolean => s.length > max;', 'export const f = (s: string, n: number): string => s.slice(0, n);'],
  },
};

for (const name of Object.keys(relearn.rules)) {
  const cases = CASES[name];
  if (cases === undefined) throw new Error(`${name} has no RuleTester case`);
  const filename = path.join(root, 'cases', 'a-key-press-may-belong-to-the-input-method', 'hit.tsx');
  tester.run(name, relearn.rules[name], {
    valid: cases.clean.map((code) => ({ code, filename })),
    invalid: cases.hit.map((hit) => ({ ...(typeof hit === 'string' ? { code: hit } : hit), filename, errors: 1 })),
  });
}
