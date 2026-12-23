export const local = new Date('2026-12-12T00:00'); // want relearn/date-names-its-zone
export const day = new Date('2026-12-12'); // want relearn/date-names-its-zone
export const given = (s: string): Date => new Date(s); // want relearn/date-names-its-zone
export const parsed = (s: string): number => Date.parse(s); // want relearn/date-names-its-zone
export const december = new Date(2026, 12, 12); // want relearn/date-names-its-zone
const MS_PER_DAY = 24 * 60 * 60 * 1000;
export const tomorrow = (d: Date): Date => new Date(d.getTime() + MS_PER_DAY); // want relearn/date-names-its-zone
export const later = (n: number): number => Date.now() + n * MS_PER_DAY; // want relearn/date-names-its-zone
export const shown = (d: Date): string => d.toLocaleDateString('en-GB'); // want relearn/date-names-its-zone
export const month = (d: Date): number => d.getMonth(); // want relearn/date-names-its-zone
