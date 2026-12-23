export const mayEnter = (given, kept) => timingSafeEqual(sha256(given), sha256(kept));
export const again = (form) => form.password === form.repeatPassword;
