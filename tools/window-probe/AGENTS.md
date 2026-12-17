# Window probe and UI tests

Read the verification, test controls and probe guides in `docs/development/gpui/` and `docs/development/performance.md`.

## Test launch

The ui-shots, ui-steps, ui-smoke and perf-native scripts implement these requirements. Follow them for custom launchers and probe changes.

- Start with --hidden. Once created, show the main window with `SetWindowPos(..., HWND_BOTTOM, ..., SWP_SHOWWINDOW | SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE)`. Monitor foreground every 50 ms. Showing normally first can take focus irreversibly.
- Match PID, Zed::Window class and title to exclude message boxes and identifier-sic helper windows.
- Check focus on an isolated CreateDesktop desktop without SwitchDesktop. Inspect GetGUIThreadInfo and window messages.
- Acquire and clean only dev.argus.taskmanager.test.<tag> directories through `scripts/lib/owned-test.mjs`.

## Steps, snapshots and audits

- Keep inventories in test-controls.md, probe.md and `docs/development/environment.md` current after control, probe command, inspectLayout or environment changes.
- Run affected steps after UI changes. Maintain assertions and record unresolved failures with reasons in known-failures.json.
- Fix layout and UI before considering audit exceptions. Never relax thresholds to pass or bypass checks with run.audit false or --no-audit without justification. Document each audit-allow.json reason. Prefer UI key matching. Keep required prefixes `Known defect:` for known defects and `Audit limitation:` for audit limitations. Mark intentional clipping with crop::partly_shown in the host. Remove expired entries with the fix.
- Describe steps in about. Put live data, environment and parity settings in run. For run.parity disable animations and move the pointer away before captures and between scrolling and zooming. Text assertions use Simplified Chinese. Use --language only to inspect layout.
- Mock snapshots settle automatically. Add waits only for timers, workers, DWM transitions or other activity outside idle detection. Set settle false for ongoing animation and audit true when needed.
- Use logical pixels except perf-native fixed physical size W H px. Preserve expectations across scales. Anchors appear after painting. Scroll with wheel before clickAnchor below the fold.
- Settings for one cache key run sequentially. Concurrent reads for that key are dropped while the previous read runs. Give record at least its duration in wait and start a step early for transitions (1200-frame limit). Send sample or use live data for moving charts. Enable real history writes with ARGUS_TEST_HISTORY=1.
- Keep strict typed host decoding for data and fixtures. Invalid fields must fail. Regenerate fragments from fixtures/history.mjs and history-picker.mjs without manual edits. Use passive for pointer and wheel operations in scenarios/.

## Analysis and performance

- Check system and UI scale in diagnostics. Reproduce fractional scaling via mock-only contentZoom or uiScale. Use `node scripts/compare-shots.mjs` with repeated baseline runs to identify real-time chart noise.
- An owned test became foreground report confirms activation because --test ignores the system pointer. No confirmation run is needed.
- Under disk or compiler load, retry first-frame shader timeouts after load subsides without increasing waits. For 0xc0000409 check the output logs/argus.log for panic at.
- `cargo test -p argus` overwrites target/debug/argus.exe. Use --keep-executable for baseline copies. Read inspections[label] and captures by name in results.json. Set ARGUS_TEST_DATA_ROOT when sandboxed APPDATA is unwritable.
- Follow the performance guide for quick versus release builds. Require consistent directions across perf-ab.mjs pairs at matched rates. Freeze source during baseline compilation. On a 165 Hz display use probe QPC/WGC for actual presentation rates. Report detailed measurements in replies as needed and keep them out of docs.
