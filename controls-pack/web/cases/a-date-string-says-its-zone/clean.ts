import { type CalendarDate, calendarDate, instant } from '../../lib/instant.ts';
export const start: Date = instant('2026-12-12T00:00:00Z');
export const birthday: CalendarDate = calendarDate('2026-12-12');
export const now = new Date();
export const copy = new Date(now.getTime());
export const fixed = new Date('2026-12-12T00:00:00+02:00');
export const inAnHour = new Date(now.getTime() + 60 * 60 * 1000);
export const shown = now.toLocaleDateString('en-GB', { timeZone: 'Europe/Athens' });
export const month = now.getUTCMonth();
