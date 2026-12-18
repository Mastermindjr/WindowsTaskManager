import assert from "node:assert/strict";
import test from "node:test";
import { readFileSync, readdirSync } from "node:fs";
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

test("personal desktop and driver sources have no HTTP client dependency", () => {
  for (const dir of ["src-gpui", "crates/argus-service"]) {
    assert.doesNotMatch(readFileSync(join(root, dir, "Cargo.toml"), "utf8"), /^reqwest\s*=/m);
  }
  for (const file of ["src-gpui/src/updater.rs", "crates/argus-service/src/driver/package.rs"]) {
    assert.doesNotMatch(readFileSync(join(root, file), "utf8"), /reqwest::|gh-proxy\.|ghfast\.|update\.argustask\.com/);
  }
});
