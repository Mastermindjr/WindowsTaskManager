// Package a previously built Windows binary. Never run or install it here.
import { createHash } from "node:crypto";
import { copyFileSync, existsSync, mkdirSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { dirname, join, relative, resolve, sep } from "node:path";
import MarkdownIt from "markdown-it";
import GithubSlugger from "github-slugger";

const root = resolve(import.meta.dirname, "..");
const source = join(root, "docs/guide");
const publication = process.argv.includes("--publication");
const build = publication ? "target/publish/quick" : "target/quick";
const output = join(root, publication ? "target/publish/personal" : "target/personal");
if (publication && existsSync(output)) {
  throw new Error("Use a fresh publication directory. Archive the previous package first.");
}
const help = join(output, "help");
const files = readdirSync(source, { recursive: true }).filter(x => x.endsWith(".md")).sort();
const pages = new Set(files.map(x => join(source, x)));
const html = path => join(help, relative(source, path).replace(/\.md$/, ".html"));
const rel = (from, to) => relative(dirname(from), to).split(sep).join("/");
const read = path => readFileSync(path, "utf8");
const write = (path, data) => {
  mkdirSync(dirname(path), { recursive: true });
  writeFileSync(path, data);
};
const esc = s => s.replaceAll("&", "&amp;").replaceAll("<", "&lt;").replaceAll(">", "&gt;").replaceAll('"', "&quot;");
const imageRoot = join(root, "docs/images");
const md = new MarkdownIt({ html: false, linkify: false });
const index = [...pages].map(path => [html(path), read(path).split("\n")[0].replace(/^# /, "").trim()]);
for (const path of pages) {
  const page = html(path);
  const slugger = new GithubSlugger();
  const links = [];
  md.renderer.rules.heading_open = (tokens, i) => {
    const slug = slugger.slug(tokens[i+1].content.replace(/[*`]/g, ""));
    return '<' + tokens[i].tag + ' id="' + esc(slug) + '">';
  };
  md.renderer.rules.link_open = (tokens, i) => {
    const [href, hash] = tokens[i].attrGet("href").split("#");
    const file = href ? resolve(dirname(path), href) : path;
    links.push(pages.has(file));
    return pages.has(file) ? '<a href="' + esc(rel(page, html(file)) + (hash ? "#" + hash : "")) + '">' : "";
  };
  md.renderer.rules.link_close = () => links.pop() ? "</a>" : "";
  md.renderer.rules.image = (tokens, i) => {
    const file = resolve(dirname(path), tokens[i].attrGet("src"));
    if (!file.startsWith(imageRoot + sep) || !/\.(png|jpe?g|webp)$/i.test(file) || !existsSync(file)) return "";
    const target = join(help, "images", relative(imageRoot, file));
    mkdirSync(dirname(target), { recursive: true });
    copyFileSync(file, target);
    return '<img loading="lazy" src="' + esc(rel(page, target)) + '" alt="' + esc(tokens[i].content) + '">';
  };
  const nav = index.map(([file, title]) => '<a href="' + esc(rel(page, file)) + '">' + esc(title) + '</a>').join("");
  const raw = read(path).replace(/<picture>[\s\S]*?<img src="([^"]+)"[^>]*>[\s\S]*?<\/picture>/gi, "![]($1)");
  write(page, `<!doctype html><html lang="en"><meta charset="utf-8">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; style-src 'unsafe-inline'; img-src 'self' file:; base-uri 'none'">
<meta name="viewport" content="width=device-width, initial-scale=1"><title>Argus · Offline guide</title>
<style>body{margin:auto;max-width:1180px;padding:2rem;font:16px/1.6 system-ui;color:#172634;display:grid;grid-template-columns:235px minmax(0,1fr);gap:3rem}nav{position:sticky;top:1rem;height:93vh;overflow:auto}nav a{display:block;padding:.28rem}a{color:#075b9c}img{max-width:100%}pre,td,th,aside{padding:10px;background:#eff5fa}pre,table{display:block;overflow:auto}h2{border-top:1px solid #cadbe8;padding-top:1rem}main{overflow-wrap:anywhere}@media(max-width:750px){body{display:block;padding:1rem}nav{position:static;height:10rem}}</style>
<nav><strong>Argus · Personal</strong>${nav}</nav><main><aside>Offline edition · <a href="${rel(page,join(help,"personal.html"))}">Profiles and differences from upstream</a>. Original screenshots may show unavailable features.</aside>${md.render(raw)}</main></html>`);
}
if (!process.argv.includes("--help-only")) {
  for (const [file, name] of [
    [join(build, "argus.exe"), "argus.exe"],
    [join(build, "argus-taskmgr-recover.exe"), "argus-taskmgr-recover.exe"],
    ["LICENSE", "LICENSE"],
    ["THIRD-PARTY-NOTICES.txt", "THIRD-PARTY-NOTICES.txt"],
    ["scripts/Argus-Profiles.cmd", "Argus-Profiles.cmd"],
    ["security-review/test-plan.md", "TEST-PLAN.md"],
  ]) {
    if (name.endsWith(".cmd")) write(join(output,name), read(join(root,file)).replace(/\r?\n/g, "\r\n"));
    else copyFileSync(join(root,file), join(output,name));
  }
  const lines = readdirSync(output, {recursive:true,withFileTypes:true}).filter(x => x.isFile() && x.name !== "SHA256SUMS.txt").map(x => {
    const file = join(x.parentPath,x.name);
    const bytes = readFileSync(file);
    if (publication) {
      const paths = [root, process.env.USERPROFILE, process.env.HOME].filter(p => p && p.length > 3);
      for (const path of paths) {
        for (const prefix of [path, path.replaceAll("\\", "/")]) {
          if (bytes.includes(Buffer.from(prefix)) || bytes.includes(Buffer.from(prefix, "utf16le"))) {
            throw new Error("Local build path in " + relative(output, file));
          }
        }
      }
    }
    return createHash("sha256").update(bytes).digest("hex") + "  " + relative(output,file).split(sep).join("/");
  });
  write(join(output,"SHA256SUMS.txt"), lines.sort().join("\n")+"\n");
}
console.log("Offline help pages:", files.length);
