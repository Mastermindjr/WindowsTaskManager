# Vendored GPUI

See `docs/development/gpui/vendor.md` for snapshots, patches and upgrades.

## Local patches

- Update ARGUS-PATCHES.md with every vendored code change. Adopt upstream solutions when available and remove corresponding patches and records.
- Isolate new code in files under gpui-pre-windows/src declared via #[path] or gpui-pre/src/argus_*.rs. Leave only integration points upstream. When extracting code preserve it verbatim except visibility and imports. Compare text and check modified upstream file counts with `node scripts/vendor-patches.mjs stat`.
- gpui-pre tests do not compile. Test behavior from src-gpui. Run `cargo test -p gpui-pre-windows --lib` directly.
- After changing view caching, replay, hover or tooltip rendering run `cargo test -p argus --test view_replay`, affected steps and `node scripts/ui-smoke.mjs <id>` with --interactions, --snapshots and --retained --require-chart-layers. Repeat retained checks with --opaque-window. Add --hover-retained for both backgrounds when changing overlays or chart_foreground.rs plan. Check whether icon animations and hidden tips still draw every frame. Identify skipped content before claiming savings.
- Longer replay can expose stale state masked by frequent upstream redraws. Obtain independent read-only review before merging.
- After changing or upgrading Div, Interactivity, TextLayout or component table rows review plain.rs, tables/cell_text.rs and tables/body.rs under src-gpui/src/frontend and run `node scripts/ui-steps.mjs table-rows`.

## Upgrades

Upgrade in target/worktrees/ to avoid repeated rebuilds. Run `node scripts/vendor-patches.mjs upgrade <version>` instead of copying registry cache files. Keep vendor-upstream local. Use init or import <version> for missing branches or versions.

For upstream rewrites reapply changes from ARGUS-PATCHES.md and the old patch to the new file. Write patches for windows 0.62 and keep its types separate from workspace 0.101. Verify dependency counts and run `node scripts/notices.mjs` after upgrading.
