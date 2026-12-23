interface Key { key: string }
export const next = (event: Key, at: number): number => (event.key === 'ArrowRight' ? at + 1 : at); // want relearn/arrow-keys-ask-direction
export const Badge = (): React.JSX.Element => <span style={{ marginLeft: 8 }}>1</span>; // want relearn/physical-side
export const Row = (): React.JSX.Element => <p className="flex md:ml-2">1</p>; // want relearn/physical-side
