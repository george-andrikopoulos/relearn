export const a = (s: string): string => s.slice(0, 20) + '...'; // want relearn/text-cut
export const b = (s: string, max: number): string => `${s.substring(0, max)}\u2026`; // want relearn/text-cut
export const c = (s: string): string => s.split('').toReversed().join(''); // want relearn/text-cut
