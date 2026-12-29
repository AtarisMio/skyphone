import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { copyFileSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import test from "node:test";

for (const code of [0, 42]) {
  test(`macOS packaging removes only its own staging files on exit ${code}`,
    { skip: process.platform !== "darwin" }, t => {
      const root = mkdtempSync(join(tmpdir(), "skyphone test-"));
      t.after(() => rmSync(root, { recursive: true, force: true }));
      const target = join(root, "output");
      const bundle = join(target, "release/bundle");
      const oldApp = join(bundle, "macos/skyphone.app");
      const image = join(bundle, "dmg/skyphone.dmg");
      mkdirSync(oldApp, { recursive: true });
      mkdirSync(join(bundle, "dmg"));
      writeFileSync(image, "previous");

      // Run the real npm entry point against a minimal project and a fake bundler.
      copyFileSync(new URL("./build-app.mjs", import.meta.url), join(root, "build-app.mjs"));
      mkdirSync(join(root, "src-tauri/src"), { recursive: true });
      writeFileSync(join(root, "src-tauri/Cargo.toml"), '[package]\nname="fixture"\nversion="0.1.0"\n');
      writeFileSync(join(root, "src-tauri/src/main.rs"), "fn main() {}");
      writeFileSync(join(root, "package.json"), JSON.stringify({
        name: "@tauri-apps/cli", exports: { "./tauri.js": "./fake.mjs" },
      }));
      writeFileSync(join(root, "fake.mjs"), `
        import { mkdirSync, writeFileSync } from "node:fs";
        const dir = process.env.CARGO_TARGET_DIR + "/release/bundle";
        mkdirSync(dir + "/macos/skyphone.app", { recursive: true });
        writeFileSync(dir + "/macos/skyphone.app/new", "");
        mkdirSync(dir + "/dmg", { recursive: true });
        writeFileSync(dir + "/dmg/skyphone.dmg", "new");
        process.exitCode = ${code};
      `);

      const run = spawnSync(process.execPath, ["build-app.mjs", "--ci"], {
        cwd: root, env: { ...process.env, CARGO_TARGET_DIR: target }, encoding: "utf8",
      });
      assert.equal(run.status, code, run.stderr);
      assert.deepEqual(readdirSync(target), ["release"]);
      assert.deepEqual(readdirSync(oldApp), []);
      assert.equal(readFileSync(image, "utf8"), code === 0 ? "new" : "previous");
    });
}
