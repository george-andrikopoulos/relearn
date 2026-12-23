export function a(row: HTMLElement, name: string): void {
  row.innerHTML = '<td>' + name + '</td>'; // want no-unsanitized/property
  row.outerHTML = name; // want no-unsanitized/property
  row.insertAdjacentHTML('beforeend', name); // want no-unsanitized/method
  document.write(name); // want no-unsanitized/method
  row.setHTMLUnsafe(name); // want no-restricted-syntax
}
export function b(link: HTMLAnchorElement, given: string): void {
  link.href = given; // want relearn/address-is-safe
  link.setAttribute('href', given); // want relearn/address-is-safe
  location.href = 'javascript:go()'; // want no-script-url relearn/address-is-safe
}
export const c = (html: string): unknown => <p dangerouslySetInnerHTML={{ __html: html }} />; // want no-restricted-syntax
export const d = (site: string): unknown => <a href={site}>Site</a>; // want relearn/address-is-safe
