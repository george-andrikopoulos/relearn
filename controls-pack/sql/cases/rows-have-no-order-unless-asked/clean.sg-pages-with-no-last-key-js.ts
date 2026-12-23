export const page = (n: number) => db.note.findMany({ orderBy: [{ createdAt: 'desc' }, { id: 'asc' }], take: 20, skip: n });
