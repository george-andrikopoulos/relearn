export const page = (n: number) => db.note.findMany({ orderBy: { createdAt: 'desc' }, take: 20, skip: n });
