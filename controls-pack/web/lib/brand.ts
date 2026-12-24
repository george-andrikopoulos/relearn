// [R:brand-a-domain-identifier] A name the checker keeps apart, at no cost when the program runs.
// Make each one in a constructor that checks, and keep the only `as` inside it.
declare const brand: unique symbol;
export type Brand<T, B extends string> = T & { readonly [brand]: B };

/** `const UserId = branded<'UserId'>('UserId', /^u_[a-z0-9]{12}$/)` */
export function branded<B extends string>(name: B, pattern: RegExp): (text: string) => Brand<string, B> {
  return (text) => {
    if (text.search(pattern) === -1) throw new TypeError(`not a ${name}`);
    // eslint-disable-next-line @typescript-eslint/no-unsafe-type-assertion -- the line above is the check
    return text as Brand<string, B>;
  };
}
