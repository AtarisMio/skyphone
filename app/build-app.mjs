import { execFileSync, spawn } from "node:child_process";
import { once } from "node:events";
import { globSync, mkdirSync, mkdtempSync, renameSync, rmSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const args = process.argv.slice(2);
const cli = fileURLToPath(import.meta.resolve("@tauri-apps/cli/tauri.js"));

async function build(env) {
  const child = spawn(process.execPath, [cli, "build", ...args], { env, stdio: "inherit" });
  for (const signal of ["SIGINT", "SIGTERM", "SIGHUP"]) {
    process.once(signal, () => child.kill(signal));
  }
  const [code] = await once(child, "exit");
  process.exitCode = code ?? 1;
}

// Keep explicit Tauri bundle selections and custom configs under caller control.
const custom = args.some(arg => /^(--(bundles|no-bundle|config|help|version)(=|$)|-[bchV])/.test(arg));
if (process.platform !== "darwin" || custom) {
  await build(process.env);
} else {
  const cargo = JSON.parse(execFileSync("cargo", ["metadata", "--format-version=1", "--no-deps"],
    { cwd: "src-tauri", encoding: "utf8" }));
  const target = cargo.target_directory;
  mkdirSync(target, { recursive: true });
  // Tauri normally removes the .app after making a DMG, but can leave it on failure.
  // Only clean our private directory. Never remove another build's .app or the user's.
  const stage = mkdtempSync(join(target, ".skyphone-"));
  try {
    const env = { ...process.env, CARGO_TARGET_DIR: stage };
    // Newer Cargo can keep intermediate objects in the existing build cache.
    if (cargo.build_directory) env.CARGO_BUILD_BUILD_DIR = cargo.build_directory;
    await build(env);
    if (process.exitCode === 0) {
      const images = globSync("**/bundle/dmg/*.dmg", { cwd: stage });
      if (images.length !== 1) throw new Error("Expected one Skyphone disk image");
      const image = join(target, images[0]);
      mkdirSync(dirname(image), { recursive: true });
      renameSync(join(stage, images[0]), image);
      console.log("Saved", image);
    }
  } finally {
    rmSync(stage, { recursive: true, force: true });
  }
}
