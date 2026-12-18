# Agent instructions

Argus is a Windows task manager with a Rust collection layer (`argus-core`, native NT APIs, no WMI) and a native GPUI Kit host and interface. Treat stutter and performance regressions as defects. See [documentation](docs/README.md) and the [roadmap](docs/roadmap.md).

Before editing a listed directory, read its own `AGENTS.md`.

| Directory | Topics |
| --- | --- |
| `crates/argus-core/` | Collection, logging, format and protocol versions |
| `crates/argus-app/` | Standard-user launches and proxy presets |
| `src-gpui/` | Native host, windows and UI |
| `vendor/` | GPUI patches and upgrades |
| `tools/window-probe/` | Test instances, steps, fixtures and measurements |
| `scripts/` | Script conventions and release validation |
| `changelog/` | Entries, translation and format. Read before releases or changelog edits |
| `.github/` | Workflow triggers, actions and release tags |
| `packaging/` | Installer text and tests |
| `docs/` | English documentation and links |
| `website/` | Site design and browser checks |

## Boundaries

- Start with `git status` and `git diff`. Preserve others' work. If replacement is necessary, save their changes as a patch first and disclose it. Retry unrelated build failures later or build in an isolated worktree.
- Obtain consent before adding capabilities requiring administrator access, drivers or privileged services. Access privileged hardware only via the existing service and fixed PawnIO modules. Within existing boundaries use reliable data of known provenance, including verified findings and open-source implementations.
- Never elevate on the developer machine. Validate assumptions at normal privilege first. Test administrative paths on disposable nightly runners or the lab VM (`scripts/lab-vm.mjs`, no additional consent needed). See `docs/development/environment.md` and report untested paths.
- Obtain separate consent for each destructive change, including dropping old formats, compatibility or features. Explain benefits and maintenance costs. Preserve existing behavior and data by default. Readers and migrations for 0.5 onward support upgrades.
- Push, tag or publish only on explicit request. Only `pnpm release` may change versions. Pushing a `v*` tag publishes a release.
- Never replace `updater.pubkey` in `resources/app.json`, disable version signature verification, read private keys or request them. Only maintainers adjust `updater.pqPubkeys` and `pqRequired`. Use temporary signing keys only in disposable clones. See `docs/development/release.md`.
- Never run packaged installers on the development machine. They overwrite uninstall entries and shortcuts.

## Protect the active desktop

- Never foreground windows, take focus, capture the whole desktop or record via desktop duplication. Use Windows.Graphics.Capture only on Argus windows.
- Use `ui-shots`, `ui-steps`, `ui-smoke` or `perf-native` for bottommost nonactivating test instances with `--test --identifier dev.argus.taskmanager.test.<tag>` and automatic cleanup. Shared identifiers conflict with installed Argus. Follow `tools/window-probe/AGENTS.md` for custom launches and isolated desktop focus tests. Avoid relaunch, shortcuts, tray activation and Task Manager replacement on the active desktop.
- Try potentially visible operations once and confirm they stay quiet before repeating. Avoid repeated popups and real system setting changes. Remove temporary entries. Close instances you start and use only isolated identifiers for test controls.
- Preserve developer instances and watchers from `start.bat`. Before multi-file edits or intermediate build failures, pause rebuilds with `node scripts/dev-hold.mjs on <reason>`. Release with `node scripts/dev-hold.mjs off` and confirm before finishing.

## Verification

Choose the smallest sufficient checks. Run them together when changes settle. Use reproduction, logs or tests for defects, measurements for performance and actual window captures for visuals (see `docs/design/window.md`).

- For documentation, instructions and comments check diffs, facts and changed links. No builds, tests or captures are necessary.
- Validate locale and resource structure. Run `pnpm i18n` for key or placeholder changes. Inspect affected layouts only.
- For local Rust changes check crate formatting, test affected logic and choose compilation, Clippy or a development build as needed.
- For static styles, layout, fonts and number formats inspect affected views and boundaries on a development build. Test changed logic.
- Check Node syntax and related test files. Follow `scripts/AGENTS.md` for isolated release testing and `website/AGENTS.md` for affected pages and interactions.
- Use `pnpm verify <your files…>` with explicit paths in shared workspaces. Register new step files and page modules in `scripts/lib/verify.mjs`. Reuse results after prose-only or commit-message edits and repeat only failed or affected checks.
- Full checks (`start.bat check` or `pnpm check`, sometimes requiring an absolute batch path) are for explicit requests, or broad interface, format, dependency or build changes. Avoid duplicating checks already scheduled by release automation. Report checks and relevant omissions.
- For UI verification use `cargo build -p argus --bin argus`. Use `node scripts/build.mjs --quick` for release behavior or preliminary performance and `node scripts/build.mjs` for final measurements and delivery. See `docs/development/build.md`.
- Follow `docs/development/gpui/verification.md` for `ui-shots.mjs`, `ui-steps.mjs` and `compare-shots.mjs`. For ongoing costs such as frame scheduling, animation, painting, caching and sampling rates read `docs/development/performance.md` and the probe instructions first. Compare with the window probe and `node scripts/perf-ab.mjs`.
- Keep the linker, toolchain and RUSTFLAGS unchanged. After dependency changes run `node scripts/notices.mjs` and commit `THIRD-PARTY-NOTICES.txt`.

## Commits and privacy

- After verification you may commit on the current branch. Follow `docs/development/release.md`. Use Conventional Commits with accurate types, optional core, service, host or ui scope, no scope for cross-module changes, and both ! and a BREAKING CHANGE footer for incompatible changes. Run `pnpm commitlint --message "<subject>"`. Describe user impact in the subject and causes and effects in the body. Omit routine checks, test narratives and agent notes.
- Use `node scripts/stage-part.mjs <file> [hunks]` for partial staging or shared changes because interactive staging is unavailable. Check `git diff --cached`.
- History, watch and privileged IPC versions may change once per release cycle. Follow the core instructions first. Development scripts clear obsolete development layouts.
- Public bug reports include `%LOCALAPPDATA%\<identifier>\logs\diagnostics\argus.log`. Never log process command lines, credentials, URL parameters, accounts, file contents or unfiltered exceptions. Follow the core path and rate-limit rules.
- Omit local usernames, home paths, installed software, habits and real serial numbers, MACs or IPs from commits. Hardware specifications are fine. Use fictional examples, documentation networks and locally administered MACs.

## Conventions and tools

- Reply in the user's language. Write code comments and documentation in English. Update `docs/` alongside behavior changes.
- Put UI text in `locales/`. Use `node scripts/locale-keys.mjs add <file>` for all languages and `theme::label` or `argus_core::tr!` in the UI. Leave logs, panics and comments out of localization. Follow `docs/development/i18n.md` and the style guide for Chinese copy.
- Rust tests must avoid exact wording and `set_locale`. Simulate English CI with `ARGUS_LOCALE=en-US cargo test --workspace`. See `.github/AGENTS.md` for 1024 × 768 constraints.
- Default preference changes need no migration. Only overrides persist in `settings.json`. Use `#[serde(default)]` on groups. Append saved-value upgrades to `MIGRATIONS` in `crates/argus-view-logic/src/prefs.rs`. Convert format or meaning at read time. Keep `Settings::migrate` idempotent.
- Isolate new features in tested modules. Split large files and avoid new cycles among top-level crate modules. Use only `argus_app::tasks` for standard launches from elevated processes.
- Preserve the repository's stable-x86_64-pc-windows-msvc override and global defaults. Use `cargo +stable-x86_64-pc-windows-msvc` outside the repository. Create isolated worktrees with `node scripts/worktree.mjs add <name>` under `target/worktrees/`.
- Reserve `target/` for disposable builds and tests. `start.bat clean all` clears it. Keep working designs in `design.local/<topic>/` and finished investigations, raw data and deliverables in `archives.local/<date>/` with a README.txt entry.
- Refresh timestamps when restoring files for Cargo. PowerShell 5.1 strips double quotes in native arguments. Save JS to a file and pass its path. Use UTF-8 BOM for Chinese PowerShell scripts.
- Edit source with editing tools. Locate relevant lines and read large files in sections. Avoid scripted anchor replacements except mechanical multi-file changes with exactly one match per anchor. In Git Bash avoid inline Node, sed or heredocs for long strings or text with backticks, dollar signs or backslashes. Pass C:/ paths to Node and avoid `python -` because it waits on stdin.
- For Windows slash arguments such as NSIS /S or taskkill /PID use PowerShell Start-Process or set `MSYS_NO_PATHCONV=1` in Git Bash.
