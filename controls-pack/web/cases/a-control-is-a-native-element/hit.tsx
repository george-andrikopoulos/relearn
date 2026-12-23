const go = (): void => { console.log('go'); };
export const a = <div onClick={go}>Remove</div>; // want jsx-a11y/no-static-element-interactions jsx-a11y/click-events-have-key-events
export const b = <span role="button">Remove</span>; // want jsx-a11y/prefer-tag-over-role
export const c = <a href="#">Open</a>; // want jsx-a11y/anchor-is-valid
export const d = <button onClick={go}>Cancel</button>; // want no-restricted-syntax
export const e = <input type="radio" aria-label="One" aria-expanded="true" />; // want jsx-a11y/role-supports-aria-props
export const f = <li onClick={go}>Remove</li>; // want jsx-a11y/no-noninteractive-element-interactions jsx-a11y/click-events-have-key-events
