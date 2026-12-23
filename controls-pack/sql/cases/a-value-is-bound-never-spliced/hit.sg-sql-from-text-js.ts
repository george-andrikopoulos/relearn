export const tables = (schema: string) => db.query(`SELECT tablename FROM pg_tables WHERE schemaname = '${schema}'`);
