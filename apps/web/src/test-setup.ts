import "@testing-library/jest-dom/vitest";

import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { initSync } from "./wasm/workspace";
initSync({module: readFileSync(resolve("src/wasm/workspace_bg.wasm"))});
