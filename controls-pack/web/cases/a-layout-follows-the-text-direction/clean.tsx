interface Key { key: string }
export function next(event: Key, at: number, list: HTMLElement): number {
  const isRtl = getComputedStyle(list).direction === 'rtl';
  return event.key === (isRtl ? 'ArrowLeft' : 'ArrowRight') ? at + 1 : at;
}
export const Badge = (): React.JSX.Element => <span style={{ marginInlineStart: 8, marginTop: 4 }}>1</span>;
export const Row = (): React.JSX.Element => <p className="flex md:ms-2 leading-6 mt-2">1</p>;
