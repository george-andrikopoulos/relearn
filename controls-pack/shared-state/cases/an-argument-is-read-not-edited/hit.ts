// want: TS2540 2
// want: TS2339 1
import type { Deep } from "../../js/deep.js";
type Opts = { port?: number; headers: Record<string, string>; tags: string[] };
export function a(o: Deep<Opts>) { o.port ??= 443; }
export function c(o: Deep<Opts>) { o.tags.push("x"); }
export function d(o: Deep<Opts>) { const p = o; p.port = 1; }
