// want: no-param-reassign 2
export function connect(opts) { opts.port ??= 443; return opts; }
export function dial(opts) { opts.headers["x"] = "1"; }
