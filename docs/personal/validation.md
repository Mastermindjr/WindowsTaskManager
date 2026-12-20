# Validate a personal release

Use these gates for each upstream integration. A successful build establishes that the code compiles. Runtime privileges, network behavior, migration and recovery need separate evidence on Windows.

## Review the staged result

In the candidate checkout, use the revisions captured in the [merge procedure](merge.md). Check each row of the [change register](changes.md) against the new implementation. Record intentional changes and unresolved findings.

```powershell
git diff --cached --check
git diff --cached --stat $target
git diff --cached $before -- .github/workflows scripts packaging resources/app.json
git diff --cached $before -- crates/argus-app/src/automation src-gpui/src/automation.rs crates/argus-service/src/user_pipe.rs
git ls-files -- docs-en website
git grep -n -I -E 'docs-en/|/zh/docs/|/en/docs/' -- docs src-gpui scripts
git grep -n -I -E 'https?://|reqwest|WinHttp|URLDownloadToFile|TcpStream|UdpSocket' -- crates src-gpui packaging
```

Inspect matches in context. Test fixtures, license URLs and developer instructions can be legitimate. Check newly introduced libraries, native calls, helper processes, scheduled jobs and renamed paths. Search results alone do not prove an absence of network activity. Check new comments and pages for untranslated Chinese while retaining multilingual UI text.

## Run local checks

Review scripts before execution. Use an isolated build with a trusted MSVC x64 toolchain, Windows SDK, Rust, Node and the locked dependencies. See the [build guide](../development/build.md). Prepare dependencies separately from runtime network tests. A frozen build should stop if its inputs are missing.

```powershell
node scripts/i18n.mjs
node scripts/docs-lint.mjs
node scripts/notices.mjs --check
node --test "scripts/tests/*.test.mjs" "scripts/tests/*.test.ts"
cargo test --frozen -p argus-core -p argus-app -p argus-service -p argus --lib -- profile:: startup_preference admin::ticket:: removal_requires rejects_nonlocal taskmgr::entrypoints:: administrator_card restart::tests:: automation::mcp:: policy_tests driver::package:: autostart::tests:: automation::tests:: sensors_card service_card
```

Check each exit code and the actual names of executed tests. If upstream renamed a module, update the filters. Run additional tests for changed logic. Test the first launch separately from a migrated profile, especially retention limits, obsolete update settings and AI access. Use [UI verification](../development/gpui/verification.md) with isolated fixtures and all three profiles.

## Build and inspect the portable folder

Build in a fresh worktree to prevent obsolete files from entering the archive. Build the helpers before the host so the launcher and recovery image are embedded. Repeat on the final committed source if it changed after testing.

```powershell
cargo build --frozen --profile quick -p argus-service --bins
if ($LASTEXITCODE -ne 0) { throw 'Helper build failed' }
cargo build --frozen --profile quick -p argus --bin argus
if ($LASTEXITCODE -ne 0) { throw 'Desktop build failed' }
node scripts/personal-bundle.mjs
if ($LASTEXITCODE -ne 0) { throw 'Packaging failed' }
Get-ChildItem target/personal
Get-FileHash target/personal/argus.exe,target/personal/argus-taskmgr-recover.exe -Algorithm SHA256
```

- [ ] Inspect the entire package against the expected file list. Include both executables, `Argus-Profiles.cmd`, `help/`, `TEST-PLAN.md`, `LICENSE`, `THIRD-PARTY-NOTICES.txt` and `SHA256SUMS.txt`. Exclude private data, secrets, dumps, logs, setup payloads and stale builds.
- [ ] Open the bundled guide offline and test contextual help in two interface languages. Check images and fragments. Verify a missing guide fails locally.
- [ ] Archive the folder outside `target/` with a distinct version and revision. Extract to a different directory and verify every file against the original manifest. Store trusted SHA-256 digests separately from the ZIP.

## Publish a personal build

Keep `main` available for upstream synchronization. Prepare the approved release on `personal`. Use a distinct tag such as `personal-0.9.1-r1`. Increment the revision for a new build of the same upstream version. Never reuse a published tag or a tag in the upstream `v*` namespace.

Use a separate PowerShell session with a clean build directory. This example remaps Windows profile paths in Rust diagnostics and strips debug information only for the publication build. Keep the toolchain and machine settings unchanged. Add equivalent mappings for other private build and dependency roots if needed.

```powershell
$env:CARGO_TARGET_DIR = Join-Path $PWD 'target/publish'
$env:CARGO_PROFILE_QUICK_DEBUG = '0'
$env:CARGO_PROFILE_QUICK_STRIP = 'true'
New-Item -ItemType Directory -Path $env:CARGO_TARGET_DIR -ErrorAction Stop
$cfg = Join-Path $env:CARGO_TARGET_DIR 'paths.toml'
$homePath = $env:USERPROFILE
$forward = $homePath.Replace('\','/')
Set-Content -LiteralPath $cfg -Encoding utf8 -Value "[build]`nrustflags=['--remap-path-prefix=$homePath=C:\build', '--remap-path-prefix=$forward=C:/build']"
cargo --config $cfg build --frozen --profile quick -p argus-service --bins
if ($LASTEXITCODE -ne 0) { throw 'Helper build failed' }
cargo --config $cfg build --frozen --profile quick -p argus --bin argus
if ($LASTEXITCODE -ne 0) { throw 'Desktop build failed' }
node scripts/personal-bundle.mjs --publication
if ($LASTEXITCODE -ne 0) { throw 'Review the failed package before retrying' }
```

Inspect `target/publish/personal` for private information. The packaging check covers literal local paths in UTF-8 and UTF-16LE. Review the files independently, including embedded resources. Distribute only the verified folder, never the entire build directory. Expect different hashes from a local diagnostic build.

Publish manually to the fork after approval. Pin the tag to the tested commit, include the corresponding source, license and notices, and attach the portable ZIP and its checksum. State the signing status and untested operations. Confirm the latest release, commit, asset sizes and digests on GitHub.

## Test and roll back per device

Follow the [Windows pilot checklist](../../security-review/test-plan.md) on disposable systems first. Use separate results for Windows 10 and Windows 11. Leave untested gates open. Keep the second PC on the known working copy until the first passes.

| Gate | Expected evidence |
| --- | --- |
| Startup | Record whether the machine uses a sign-in entry, a scheduled task, a Windows service or several components. Check their executable paths and arguments. Confirm one desktop instance, the correct profile, actual token and no duplicate launch. |
| Permissions | Cancel and approve one-time elevation, return to the previous profile and revoke automatic elevation. Confirm standard callers cannot mutate privileged state. Check old service compatibility before reuse. |
| Data | Back up settings, the local profile, history and custom data directories. Verify upgrades on copies. Check retention, redaction, old formats and rollback without data loss. |
| Network and MCP | Observe DNS, TCP, HTTPS and SMB attempts at startup, idle, resume and shutdown. Test discovery and denial before a local read. Do not send private readings to a cloud model. |
| Hardware | Verify driver provenance, rejected packages and fallback without a driver. Compare sensor readings, overhead and resume behavior against HWiNFO. Check other software still works. |
| Task Manager | Check native behavior first. On an isolated system test consent, conflict refusal, activation, failure fallback, reboot, ordinary restore and standalone recovery with the UI unavailable. |

Before changing an installed path, exit the tray instance and restore native Task Manager if redirected. Preserve the old folder. Use the supported controls to update or revoke grants and repair registered components. Recheck the actual sign-in target, service version and elevation after reboot. Copying a new portable folder alone does not update every protected copy.

If a gate fails, stop deployment. Restore the native manager using the trusted recovery executable if needed. Disable the candidate's sign-in and administrator authorization. Restore the known working files and compatible data backup, re-establish only the previous registrations and verify the next sign-in. Avoid opening a migrated database with an older binary until downgrade support is confirmed.

## Release record

Create a dated Markdown file in this folder for each accepted integration. Keep machine-specific evidence, paths and personal data outside Git. Duplicate this table and fill in the values.

| Field | Record |
| --- | --- |
| Date and release | Upstream version, source, tag or full commit, authenticity evidence |
| Git history | Previous personal commit, common base, incoming commit, merge parents, final build commit |
| Decisions | EN and R01–R20, new risks, exceptions, conflict resolutions, owner decisions |
| Build | Toolchain versions, dependency changes, notices, build flags, signing status |
| Artifacts | Executable, recovery tool and ZIP hashes, manifest verification, backup reference |
| Automated checks | Commands, test counts, failures, skips, warnings and limitations |
| Windows 10 | Startup, privileges, privacy, history, hardware and recovery results |
| Windows 11 | Startup, privileges, privacy, history, hardware and recovery results |
| Outcome | Accepted, deferred or rolled back per device, unresolved issues and next action |

## Original pilot evidence

The 0.9.1 profiles build at `94f9bc1d` used Rust 1.100.1, MSVC x64 and the quick profile. It was unsigned. The Visual Studio catalog digest differed from the channel metadata. Package hashes and compiler and SDK installer signatures were checked separately. Use independently trusted build inputs for a future release.

| Artifact | Recorded SHA-256 |
| --- | --- |
| `argus.exe` | `10dbaeeb430c32ff1a57f5d4a2e0b59f5570c642b64e7ed729d40fa65f5812ce` |
| `argus-taskmgr-recover.exe` | `c205ead4ff0303247a175b77707dcb9226a700d07341e5ff720cf52b5b0fcef3` |
| Profiles ZIP | `aaa25ca2b98c3706e880258efd02e48cea399768811d000e0838664ea81b53ba` |

The pilot passed 32 selected Rust tests and 279 JavaScript tests. One WinGet check was skipped. Three isolated profile layouts, 734 help references and local MCP discovery, denial and aggregate reading were checked. These counts describe that build only.

The owner reports automatic startup configured. The activation mechanism and real sign-in behavior have not been independently verified. Real elevation, system integration, driver maintenance, recovery, network capture and full two-device acceptance remain separate checks.

## Windows 11 validation on 20 December 2026

The local 0.9.1 validation build preceded commit `53c0c53e9d2c`, which records the UI and translation changes. These hashes identify that installed package only. Generate a fresh manifest for every rebuild.

| Artifact | Recorded SHA-256 |
| --- | --- |
| Desktop, service, administrator and replacement UI | `ca8c364b06ce0e5f5fece364f4bc5569df472e85ebfc171ab08f84ce9b33a07b` |
| Independent and protected recovery tool | `d4b6bb8c79f1e8063458ef47d415a1cb78dec7a3243e664394dc1bef7b133bef` |
| Package manifest covering 39 files | `b1652a9bc2ce2fd916990c8b639b4a7f4c1488d09beeaf55f7a8597b53a3361b` |

| Area | Observed | Still to check |
| --- | --- | --- |
| Upgrade | All 39 installed files matched the manifest. The privileged service and PawnIO were running. | Test an upgrade with replacement already active on a disposable system. This installation enabled replacement after the update. |
| Task Manager | Both registry views pointed to the protected launcher. The owner confirmed Ctrl+Shift+Esc opened Argus. One UI was running and the native executable retained a valid signature. | Test cold launch, taskbar access, restart, temporary native access and both restore paths. Matching recovery files alone cannot establish rollback. |
| Sensors | Pasting the official local path worked with PawnIO 2.2.0. CPU and memory temperatures appeared. | Retest the blank elevated picker. Check controller support before expecting motherboard readings. |
| Privacy and MCP | A synthetic client query and revocation passed. Sampling showed no Argus network endpoints over 30 minutes. | Test disconnected operation, DNS and blocked attempts. Check the client indicator and AI help routing, which opened the index. |

Windows 10 remains unverified. Repeat the [Windows checklist](../../security-review/test-plan.md) on each target version. Keep device-specific evidence private.
