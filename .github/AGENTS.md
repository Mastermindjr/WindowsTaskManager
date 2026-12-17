# Workflows

See `docs/development/release.md` for triggers and releases.

- Avoid push-triggered CI checks. Keep all scheduled jobs in `workflows/nightly.yml` and use stable Rust.
- Nightly runs elevated with UAC off on a disposable runner. Gate installer, service and hardware tests with `ARGUS_DISPOSABLE_MACHINE=1`. Register full paths for new or moved ignored live tests in `scripts/lib/live-tests.mjs`, except subprocess-only cases.
- Inspect `report.json`, `summary.json` and logs before changing failed jobs. Artifacts expire after seven days.
- Keep individual `workflows/check.yml` steps aligned with `pnpm check`.
- Pin actions to commit SHAs with trailing version comments. Resolve with `gh api repos/<owner>/<repo>/git/ref/tags/<tag>` and dereference annotated tags.
- Use `shell: pwsh` for slash arguments such as NSIS `/S` or `/D=…`.
- English Windows runners default to 1024 × 768. Avoid exact text assertions and larger real windows. Nightly sets 1920 × 1080 with `Set-DisplayResolution` before UI checks. WGC returns `E_INVALIDARG`, so use PrintWindow for stills and skip recording. Log EcoQoS parameter errors on windows-2022 without aborting.
- WARP may shift colors by two after scrolling. Use `--parity-tolerance 2` for nightly steps.
- Rerun the whole failed Cargo test command after a fix. It stops at the first failing test executable.
- If release fails before Publish release, obtain consent and verify with `gh release view <tag>` before replacing an unpublished tag. Never move or delete published tags or force-push main for this.
