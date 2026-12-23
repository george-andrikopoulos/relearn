export const filter = (attribute: string, name: string) => new EqualityFilter({ attribute, value: name });
export const log = (id: string) => `response(id=${id})`;
