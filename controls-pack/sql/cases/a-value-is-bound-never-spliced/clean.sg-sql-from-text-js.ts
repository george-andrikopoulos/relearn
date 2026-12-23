export const tables = (schema: string) => db.query('SELECT tablename FROM pg_tables WHERE schemaname = $1', [schema]);
export const one = (id: string) => sql`SELECT a FROM t WHERE id = ${id}`;
export const count = (t: Table) => db.query(`SELECT count(*) FROM ${KNOWN[t]}`);
