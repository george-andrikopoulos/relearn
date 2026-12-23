export function connect(opts) { const port = opts.port ?? 443; return { ...opts, port }; }
export function add(list, x) { return [...list, x]; }
