// [R:a-date-string-says-its-zone] The only way from text to a Date, and the only name for a day without a time.
import { type Brand, branded } from './brand.ts';

const WITH_ZONE = /^\d{4}-\d\d-\d\dT\d\d:\d\d(:\d\d(\.\d+)?)?(Z|[+-]\d\d:\d\d)$/;

export function instant(text: string): Date {
  if (!WITH_ZONE.test(text)) throw new RangeError('a time needs its offset, such as 2026-12-12T09:00:00Z');
  // eslint-disable-next-line relearn/date-names-its-zone -- the one place, after the check
  const at = new Date(text);
  if (Number.isNaN(at.getTime())) throw new RangeError('no such time');
  return at;
}

/** A birthday or a due date: no time and no zone, so it is not a Date. */
export type CalendarDate = Brand<string, 'CalendarDate'>;
export const calendarDate: (text: string) => CalendarDate = branded('CalendarDate', /^\d{4}-(0[1-9]|1[0-2])-(0[1-9]|[12]\d|3[01])$/);
