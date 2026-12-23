export function mayEnter(password) {
  return password === process.env.ADMIN_PASSWORD_HASH || password !== process.env.AUTH_TOKEN;
}
export const sameHash = (given, row) => given === row.passwordHash;
