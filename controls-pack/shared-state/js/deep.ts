/** [R:an-argument-is-read-not-edited]: declare a parameter as `Deep<Options>`, and an edit of it does not compile. */
export type Deep<T> = T extends (...a: never[]) => unknown ? T : { readonly [K in keyof T]: Deep<T[K]> };
