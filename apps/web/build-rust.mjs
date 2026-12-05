import { spawnSync } from "node:child_process";
import { mkdirSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const root = dirname(fileURLToPath(import.meta.url));
const target = resolve(process.env.CARGO_TARGET_DIR || join(root, "rust", "target"));
const output = join(root, "src", "wasm");
function run(command, args, env = process.env) {
  const result = spawnSync(command, args, { cwd: root, env, stdio: "inherit" });
  if (result.error) throw result.error;
  if (result.status !== 0) process.exit(result.status || 1);
}
mkdirSync(output, { recursive: true });
run("cargo", ["build", "--locked", "--manifest-path", "rust/Cargo.toml", "--release", "--target", "wasm32-unknown-unknown"], {
  ...process.env, CARGO_TARGET_DIR: target,
  CARGO_ENCODED_RUSTFLAGS: [
    process.env.CARGO_ENCODED_RUSTFLAGS,
    "--remap-path-prefix=" + root + "=/relay/web",
    "--remap-path-prefix=" + (process.env.CARGO_HOME || join(process.env.USERPROFILE || process.env.HOME, ".cargo")) + "=/cargo"
  ].filter(Boolean).join("\x1f")
});
run("wasm-bindgen", ["--target", "web", "--remove-name-section", "--remove-producers-section", "--out-dir", output, "--out-name", "workspace",
  join(target, "wasm32-unknown-unknown", "release", "relay_web.wasm")]);
