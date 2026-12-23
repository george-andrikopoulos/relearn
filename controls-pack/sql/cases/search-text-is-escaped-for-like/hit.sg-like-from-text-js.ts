export const find = (q: string) => db.all('SELECT id FROM t WHERE name LIKE ?', [`%${q}%`]);
