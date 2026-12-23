export function open(page: HTMLElement, button: HTMLElement): void {
  page.inert = true; // want relearn/hidden-by-hand
  button.focus();
}
export function hide(part: Element): void { part.setAttribute('aria-hidden', 'true'); } // want relearn/hidden-by-hand
export const Behind = ({ isOpen }: { isOpen: boolean }): React.JSX.Element => <main aria-hidden={isOpen}>1</main>; // want relearn/hidden-by-hand
