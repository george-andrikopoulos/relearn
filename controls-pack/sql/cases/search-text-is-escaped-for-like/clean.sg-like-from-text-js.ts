export const find = (q: string) => db.all("SELECT id FROM t WHERE name LIKE ? ESCAPE '!'", [`%${escapeLike(q)}%`]);
export const width = (n: number) => `${n}%`;
