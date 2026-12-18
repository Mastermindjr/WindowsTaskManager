import assert from "node:assert/strict";
import test from "node:test";
import { copyFileSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { spawnSync } from "node:child_process";

const root = fileURLToPath(new URL("../../", import.meta.url));
const help = join(root, "target/personal/help");

test("the English guide has no external assets, scripts or broken local targets", () => {
  const built = spawnSync(process.execPath, ["scripts/personal-bundle.mjs", "--help-only"], {
    cwd: root, encoding: "utf8", windowsHide: true,
  });
  assert.equal(built.status, 0, built.stderr);
  const pages = readdirSync(help, {recursive: true}).filter(path => path.endsWith(".html"));
  assert(pages.includes("personal.html"));
  for (const page of pages) {
    const file = join(help, page);
    const content = readFileSync(file, "utf8");
    assert.doesNotMatch(content, /<script\b/i);
    for (const [, value] of content.matchAll(/(?:href|src)="([^"]*)"/g)) {
      const [path, anchor] = decodeURIComponent(value).split("#");
      assert(!/^(?:[a-z]+:|[/\\])/i.test(path), value);
      const target = path ? resolve(dirname(file), path) : file;
      assert(!relative(help, target).startsWith(".."), value);
      const raw = readFileSync(target);
      if (anchor) assert(raw.toString().includes('id="' + anchor + '"'), value);
    }
  }
});

test("publication isolates artifacts and rejects embedded user paths", t => {
  const parent = join(root, "target");
  mkdirSync(parent, { recursive: true });
  const dir = mkdtempSync(join(parent, "test-personal-release-"));
  t.after(() => rmSync(dir, { recursive: true, force: true }));
  const profile = "C:\\Users\\Example";
  for (const [mode, encoding] of [["clean", null], ["native", "utf8"], ["wide", "utf16le"]]) {
    const cwd = join(dir, mode);
    const files = ["scripts/Argus-Profiles.cmd", "docs/guide/personal.md", "LICENSE",
      "THIRD-PARTY-NOTICES.txt", "security-review/test-plan.md",
      "target/publish/quick/argus-taskmgr-recover.exe", "target/publish/quick/argus.exe"];
    for (const file of files) {
      mkdirSync(dirname(join(cwd, file)), { recursive: true });
      writeFileSync(join(cwd, file), "fixture");
    }
    const script = "scripts/personal-bundle.mjs";
    copyFileSync(join(root, script), join(cwd, script));
    if (encoding) writeFileSync(join(cwd, files.at(-1)), Buffer.from(profile, encoding));
    const build = () => spawnSync(process.execPath, [script, "--publication"], {
      cwd, env: { ...process.env, USERPROFILE: profile }, windowsHide: true, encoding: "utf8",
    });
    const result = build();
    if (encoding) {
      assert.notEqual(result.status, 0);
      assert.match(result.stderr, /Local build path/);
    } else {
      assert.equal(result.status, 0, result.stderr);
      const manifest = readFileSync(join(cwd, "target/publish/personal/SHA256SUMS.txt"), "utf8");
      assert.match(manifest, /  argus-taskmgr-recover\.exe/);
      assert.notEqual(build().status, 0);
    }
  }
});

test("personal desktop and driver sources have no HTTP client dependency", () => {
  for (const dir of ["src-gpui", "crates/argus-service"]) {
    assert.doesNotMatch(readFileSync(join(root, dir, "Cargo.toml"), "utf8"), /^reqwest\s*=/m);
  }
  for (const file of ["src-gpui/src/updater.rs", "crates/argus-service/src/driver/package.rs"]) {
    assert.doesNotMatch(readFileSync(join(root, file), "utf8"), /reqwest::|gh-proxy\.|ghfast\.|update\.argustask\.com/);
  }
});
