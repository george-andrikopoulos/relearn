// Runs ESLint and the TypeScript compiler over the .js and .ts cases. Exit 0 only when each file gives
// exactly the errors its `// want:` lines name, and a clean file gives none.
import { ESLint } from "eslint";
import ts from "typescript";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";

const dir = resolve(import.meta.dirname, "../cases/an-argument-is-read-not-edited");
const eslint = new ESLint({ cwd: resolve(dir, "../.."), overrideConfigFile: resolve(import.meta.dirname, "eslint.config.js") });
const options = { strict: true, noEmit: true, types: [], target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.NodeNext };
let bad = 0;
for (const name of ["hit.js", "clean.js", "hit.ts", "clean.ts"]) {
  const file = resolve(dir, name);
  const ids = name.endsWith(".js")
    ? (await eslint.lintFiles([file]))[0].messages.map((m) => m.ruleId ?? "parse")
    : ts.getPreEmitDiagnostics(ts.createProgram([file], options)).map((d) => `TS${d.code}`);
  const got = Object.entries(Object.groupBy(ids, (i) => i)).map(([i, all]) => `${i} ${all.length}`).sort();
  const want = [...readFileSync(file, "utf8").matchAll(/^\/\/ want: (.*?)\r?$/gm)].map((m) => m[1]).sort();
  const same = got.join() === want.join();
  if (!same) bad += 1;
  console.log(`${same ? "ok  " : "FAIL"} ${name}: ${got.join(", ") || "silent"}`);
}
console.log(bad ? `${bad} failed` : "4 files as named");
process.exitCode = bad ? 1 : 0;
