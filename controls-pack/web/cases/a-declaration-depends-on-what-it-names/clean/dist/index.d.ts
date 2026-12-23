import type { Readable } from "node:stream";
import type { z } from "zod";
export declare const shape: z.ZodString;
export declare function read(path: string): Readable;
/** The two members it needs, so that no DOM types are asked of the user. */
export declare function show(where: { hidden: boolean; focus(): void }): void;
