// Stylelint rules for mistakes that no published plugin reports. Loaded by .stylelintrc.json.
import stylelint from 'stylelint';

function plugin(name, message, find) {
  const ruleName = `relearn/${name}`;
  const rule = (isOn) => (root, result) => {
    if (!isOn) return;
    find(root, (node) => { stylelint.utils.report({ ruleName, result, node, message: `${message} (${ruleName})` }); });
  };
  rule.ruleName = ruleName;
  rule.messages = { it: message };
  return stylelint.createPlugin(ruleName, rule);
}
const inside = (node, test) => { for (let n = node.parent; n; n = n.parent) if (test(n)) return true; return false; };
const isAt = (name, params) => (n) => n.type === 'atrule' && n.name.toLowerCase() === name && (params === undefined || params.test(n.params));

export default [
  // [R:specificity-stays-flat-with-layers]
  plugin('in-a-layer', 'What is in no layer wins over all of them. Put it in a @layer.', (root, say) => {
    root.walkRules((r) => { if (!inside(r, isAt('layer')) && !inside(r, isAt('keyframes')) && !inside(r, isAt('font-face'))) say(r); });
    root.walkAtRules('import', (a) => { if (!/\blayer\b/.test(a.params)) say(a); });
  }),
  // [R:a-page-follows-the-readers-settings]
  plugin('motion-is-asked-for', 'Motion makes some people ill. Put it in @media (prefers-reduced-motion: no-preference).', (root, say) => {
    root.walkDecls(/^(animation|transition)(-name|-property|-duration)?$|^scroll-behavior$/, (d) => { if (!/^(none|0s|auto|initial|unset)$/.test(d.value) && !inside(d, isAt('media', /prefers-reduced-motion:\s*no-preference/))) say(d); });
  }),
  // [R:a-layout-holds-at-320-pixels]
  plugin('track-can-shrink', 'A 1fr track is never narrower than its longest word. Write minmax(0, 1fr).', (root, say) => {
    root.walkDecls(/^grid-(template-columns|auto-columns)$/, (d) => { if (/\d*\.?\d+fr/.test(d.value.replaceAll(/minmax\([^()]*(\([^()]*\)[^()]*)*\)/g, ''))) say(d); });
  }),
  // [R:a-layout-follows-the-text-direction] beside property-layout-mappings and value-keyword-layout-mappings of stylelint
  plugin('sides-in-a-shorthand', 'The second value is always the right side and the fourth the left. Write the -inline-start or the -inline-end property.', (root, say) => {
    root.walkDecls(/^(margin|padding|inset|border-width|border-style|border-color|scroll-margin|scroll-padding|border-radius)$/i, (d) => {
      const [a, b, c, e, ...more] = d.value.replace(/\s*!important$/i, '').split(/\s+(?![^(]*\))/);
      if (e === undefined || more.length > 0) return;
      if (d.prop.toLowerCase() === 'border-radius' ? a !== b || c !== e : b !== e) say(d);
    });
  }),
  // [R:a-layout-holds-at-320-pixels]
  plugin('no-fixed-width', 'This is wider than a phone. Limit it, and do not fix it: max-width, or width: min(100%, ..).', (root, say) => {
    root.walkDecls(/^(min-)?(width|inline-size)$/, (d) => {
      const [, n, unit] = /^(\d*\.?\d+)(px|rem|em)$/.exec(d.value) ?? [];
      if (n !== undefined && Number(n) * (unit === 'px' ? 1 : 16) > 288 && !inside(d, isAt('media', /min-width|width\s*>/))) say(d);
    });
  }),
];
