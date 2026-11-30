import { build } from "./scripts/build-options.mjs";

await build({ entryPoints: ["src/esbuild-entry.ts"], bundle: true, outdir: "dist" });
