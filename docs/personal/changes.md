# Personal edition change register

This register maps the accepted decisions to the 0.9.1 implementation. The R numbers preserve the original review identifiers. Paths are relative to the repository root. If upstream moves a file, locate the behavior and its callers before resolving a conflict.

## History and evidence

| Revision | Contribution |
| --- | --- |
| `68659c5a` | Original 0.9.0 base before the English adaptation |
| `2526283a` | Consolidated documentation, translated source comments and corrected English help routes |
| `fb3e8170` | Merged 19 upstream commits through `cb23ea30` and reconciled new translations, links and shared assets |
| `a3131489` | Introduced offline packaging, profile restrictions, local help and repository cleanup |
| `94f9bc1d` | Added persistent profiles, reversible elevation, local driver management and optional Task Manager replacement |
| `a85719bc`, `fc181851` | Isolated portable packaging and checked release binaries for developer paths |
| `53c0c53e9d2c` | Added manual PawnIO path entry, adjusted picker ownership, replaced overlapping copy notices and shortened Spanish labels |

To inventory the exact file changes, including removals and renames, use the following read-only commands. The second parent of the merge is the synchronized source. Comparing against it isolates the English adaptation after conflict resolution.

```powershell
git show --no-patch --format="%H %P %s" fb3e8170
git diff --stat fb3e8170^2 fb3e8170
git diff --name-status --find-renames cb23ea30 94f9bc1d
git diff cb23ea30 94f9bc1d -- crates/argus-service/src
```

## Local operation and language

| ID | Behavior and reason | Implementation and regression check |
| --- | --- | --- |
| EN | One English documentation tree avoids divergent help. Preserve localized product text, language examples, test data, credits and historical translations. | `docs/`, `locales/`, `readme/`, `changelog/`. Translate new Chinese prose and comments. Resolve both old documentation trees into the correct English pages and anchors. |
| R01 | Remove automatic and manual online update checks, prompts and background scheduling. Keep version information. | `src-gpui/src/updater.rs`, `commands/updates.rs` under the same directory, tray, onboarding and settings. Test startup, resume, manual actions and old saved preferences. Inert compatibility code may remain. |
| R02 | Ignore obsolete updater proxies and remove mirrors and fallback routes to avoid unexpected destinations. | `crates/argus-app/src/config.rs` and `settings.rs`. Check migrated configurations with a legacy route. Leave Windows proxy settings untouched. |
| R03 | Eliminate update transport, retries and execution of cached installers. Keep local verification. | Check for replacements for `update_transport.rs` and `update_check.rs`, installer hooks and manual package handlers. Never weaken signature checks or change trusted keys during a merge. |
| R08 | Avoid remote metadata lookups that can initiate SMB or name resolution. | `crates/argus-core/src/meta.rs`. Test UNC, mapped drives, redirected paths, shell icons and local executables. Recognized remote paths should skip metadata without losing process statistics. |
| R12 | Remove public community, feedback and release actions. Keep attribution and notices. | `src-gpui/src/frontend/pages/about.rs`, `frontend/star.rs`, installer and tray. Check for automatic browser launches and uploads. |
| R15 | Keep routine runtime independent of external services. | Review Cargo manifests, native APIs, subprocesses and dependencies. Observe attempted and completed traffic. Optional firewall instructions are in the Windows checklist. No rule is installed automatically. |
| R20 | Bundle English help from source before removing website infrastructure. | `scripts/personal-bundle.mjs`, `src-gpui/src/help.rs` and `platform/windows.rs` under the host. Check the local destination, images, fragments, paths with spaces and missing-help behavior. |

## Windows permissions and hardware

| ID | Behavior and reason | Implementation and regression check |
| --- | --- | --- |
| Profiles | Basic is the initial default. Monitoring adds approved reads. Administration exposes advanced tools. Invalid or repeated choices fall back to Basic. | `crates/argus-core/src/profile.rs` and `crates/argus-app/src/settings.rs`. The device preference is `startup-profile` under the identifier's local application data directory. Explicit `--profile=basic`, `--profile=monitoring` and `--profile=administration` override it for one launch. |
| Startup | Keep tray sign-in, shortcut launches, the effective token indicator, automatic authorization and temporary elevation distinct. | `src-gpui/src/lib.rs`, `admin.rs`, `autostart.rs`, `restart.rs`, `frontend/pages/settings/personal.rs` and `crates/argus-service/src/admin/`. Resolve the profile before elevation. Test UAC cancellation, return to the previous profile and permanent revocation. |
| R04 | Allow optional kernel sensors without online setup. Never accept arbitrary driver modules. | `crates/argus-service/src/driver/` and `vendor/pawnio/` in that crate. Check package size, SHA-256, Authenticode and protected staging. Keep Browse and manual path entry for the pinned 2.2.0 setup, with separate confirmation in `src-gpui/src/frontend/pages/settings/personal.rs`. Legacy 2.0.1 is limited to migration. Reject unknown versions and conflicting registrations. |
| R05 | Limit privileged IPC to authorized local clients. Enforce mutation checks in the service. | `protocol.rs`, `verified.rs`, `pipe_server.rs`, `security.rs` and `lib.rs` in `crates/argus-service/src/`. Keep the Personal pipe separate from legacy services. Authenticate the current caller and require high integrity for mutations. Review every new operation before classifying it as a query. |
| R07 | Keep replacement opt-in and reversible even when the desktop fails. | `crates/argus-service/src/taskmgr/`, `src-gpui/build.rs` and the bundle script. Recheck service eligibility, conflicts, confirmation, native fallback, recovery path and standalone `argus-taskmgr-recover.exe`. |
| R09 | Keep elevated task identities available only on explicit request. | `frontend/dialogs/run_task.rs` in the host and `crates/argus-app/src/tasks/uac_pipe.rs`. Confirm the target and identity. Reset risky choices. SYSTEM and TrustedInstaller apply to launched tasks, never the default desktop. |
| R10 | Restrict manual dumps because they can contain credentials. | `crates/argus-core/src/dump.rs` and `frontend/dialogs/process_actions.rs`. Require Administration and confirmation. Check protected processes, cancellation and remote temporary folders. Treat local dumps as sensitive. |

The service can expose readings to other programs under the authorized account. Profiles restrict the Argus client. They do not sandbox other processes. Selecting Basic does not uninstall the service, remove a shared driver, undo Task Manager replacement or revoke a separately granted startup authorization.

### R04 — Offline PawnIO setup and sensor verification

The original automatic setup downloaded the installer. Personal resolves the automatic setup package as `PawnIO-2.2.0.exe` beside the running executable. The portable package does not include that file. A missing file can produce `0x20000101` before any installer runs. Keep the explicit local path option independent of this lookup.

- Preserve the path field, optional **Browse** button and separate confirmation in `src-gpui/src/frontend/pages/settings/personal.rs`. Accept a quoted absolute path copied from Explorer. Selecting or pasting a file must never start it. The confirmation must identify the action and selected file.
- Preserve the picker ownership and cancellation handling in `src-gpui/src/frontend/file_picker.rs` and `src-gpui/src/platform/file_picker.rs`. On Windows 11 the elevated picker became visible but its folder view could remain blank. Pasting the path directly worked. Keep this fallback until both standard and elevated browsing pass a live retest.
- Before setup, require Advanced administration, elevation, the authorized service and disabled kernel readings. Keep local path validation, protected staging, pinned SHA-256 and signature verification. See [Kernel sensors](../guide/settings/kernel-sensors.md). Enable readings separately after installation. An application update should preserve an existing shared driver.
- On 20 December 2026, manual installation of 2.2.0 succeeded. Windows reported a signed, running driver. Argus showed CPU temperatures, per-core data and two DDR5 temperature sensors. Motherboard fan readings depend on the supported controller. The NCT6687D is absent from the current chip list.

### R07 — Personal Windows deployment

See the [Windows 11 validation record](validation.md#windows-11-validation-on-20-december-2026) for the tested installation order and remaining checks. For an existing replacement, inspect ownership and recovery records first. Stop if another program owns the redirection. Test the upgrade and rollback on a disposable copy before changing a working installation.

Keep the portable application and its English help together under `C:\Program Files\Argus`. Verify the package manifest before updating. Keep an independent matching recovery executable outside both installation directories. Preserve the existing profile, startup authorization, sensor preference and user data. Refresh protected administrator and service copies through the application's maintenance operations. Never overwrite the privileged runtime records with portable files.

Task Manager replacement remains an explicit device choice. After updating, exit older copies and open the installed application. In **Settings → Permissions**, check the authorized service and Advanced administration, then confirm replacement. Record the displayed recovery path. Verify the shortcut, the taskbar menu, temporary native access and restoration independently. A passing simulated confirmation or a successful package update does not establish that Windows has switched managers. Retest after a user-initiated reboot.

## Data and tooling

| ID | Behavior and reason | Implementation and regression check |
| --- | --- | --- |
| R06 | Freeze desktop MCP behavior and the existing opt-in. Avoid unexpected disclosure through expanded tool access. | `crates/argus-app/src/automation/`, `src-gpui/src/automation.rs` and `crates/argus-service/src/user_pipe.rs`. Compare tool names, response fields, account checks and transport. Baseline discovery reports ten read-only tools. The bridge starts before administrator routing. |
| R11 | Keep local history with bounded defaults of seven days and 512 MiB. Preserve existing settings and data. | `crates/argus-app/src/settings/store.rs` and `crates/argus-core/src/history/`. Review migration, recording groups, storage paths, clearing, diagnostic redaction and downgrade compatibility. |
| R13 | Review the supply chain independently of runtime networking. | Compare Rust and JavaScript lockfiles, vendored code, build scripts, binary resources and licenses. Reassess known advisories and regenerate `THIRD-PARTY-NOTICES.txt` when required. |
| R14 | Produce a private unsigned portable build with independent integrity records. | `scripts/personal-bundle.mjs` creates `SHA256SUMS.txt`. Keep a separate trusted copy of the manifest and ZIP digest. A digest alone does not identify a publisher. |
| R16 | Remove VM lab, SSH provisioning, desktop agent and VM benchmark automation. | Inspect `scripts/`, package commands, tests and nightly jobs. Preserve local benchmarks and synthetic fixtures. |
| R17 | Keep automated issue submission to AI out of the fork. | Check workflow triggers, model configuration and scripts. Retain independent comment moderation and triage. This decision does not remove desktop MCP. |
| R18 | Retire the website and deployment jobs. Preserve shared assets and tooling. | Check `sponsors/`, `scripts/lib/browser.mjs`, workspace entries, dependencies and guide images. Exclude stale generated website content from the package. |
| R19 | Keep public publishing, external signing and package submissions disabled. | Review all of `.github/workflows/` including new filenames. The baseline retains checks, comment guard, issue triage and nightly validation. Local release helpers may remain. Review their behavior before execution. |

The [validation guide](validation.md) separates implemented behavior from tests still requiring a disposable Windows system.
