import type { Deep } from "../../js/deep.js";
type Opts = { port?: number; headers: Record<string, string>; tags: string[] };
export function a(o: Deep<Opts>) { return { ...o, port: o.port ?? 443, headers: { ...o.headers, x: "1" } }; }
