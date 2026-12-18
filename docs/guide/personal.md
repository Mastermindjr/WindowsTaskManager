# Argus Personal

Use **About → User guide** to open the bundled English help. Keep the help directory beside the executable. Some reference pages and screenshots describe upstream features. The following differences apply to this build.

## Starting a session

The first launch uses Basic. Choose **Settings → Permissions → Startup profile** to set the next default for your Windows account on this device. Choose **Exit Argus** to leave the tray before starting a new session. A second launch activates the existing instance. The active profile and actual Windows permission level appear together above the selector.

For a one-session override, run `Argus-Profiles.cmd` and choose a profile. The launcher leaves the saved default unchanged. An unknown or duplicated profile argument falls back to Basic.

| Profile | Launch argument | Capabilities |
| --- | --- | --- |
| Basic | `--profile=basic` | Normal Windows permissions, live monitoring, local history and ordinary tasks |
| Advanced monitoring | `--profile=monitoring` | Adds optional service queries and kernel sensors. Privileged mutations are refused for a standard caller. |
| Advanced administration | `--profile=administration` | Adds advanced task identities and confirmed dumps. Service mutations require an elevated caller. |

Profiles do not grant rights or sandbox programs. An externally elevated process retains its Windows rights. To start in the tray, turn on **Settings → Startup and tray → Start when signing in to Windows**. Do not duplicate this with a separate scheduled task.

## Elevation and recovery

- For one session, choose **Elevate once** from a standard session of an eligible administrator account. Confirm Windows consent. You should see Advanced administration and administrator rights. Choose **Return to standard** to restart with the previous profile and a standard token. Closing entirely ends the override. The next ordinary start uses the saved default. Changes already made and processes you launched can outlive the session.
- For automatic elevation, save Advanced administration as the startup profile, exit and reopen. Turn on **Allow running as administrator** and approve Windows authorization for this copy. The profile alone grants nothing. Returning to standard for one session leaves that authorization intact. Turn the switch off to revoke it permanently. Choosing Basic or Advanced monitoring bypasses the grant on normal startup but leaves it installed.
- Before elevating, check **Settings → AI access**. If enabled, a same-account client may read data collected by the elevated desktop. Disable sharing first if that is undesirable. Keep SYSTEM and TrustedInstaller for individual tasks only.
- [Replace Task Manager](settings/task-manager.md) is optional. Start with the native manager. Before enabling replacement, keep the separate `argus-taskmgr-recover.exe` and record the recovery path. Restore before moving or deleting a portable installation. Removing a service or shared driver is a separate action.

## Offline operation

There is no update worker, public proxy fallback or installer download. To upgrade, review a new source revision and build a separate copy. Preserve the previous folder and settings until validation succeeds. Never run two editions against the same settings simultaneously. The program skips recognized remote executable paths for automatic metadata extraction. Missing details or generic icons are expected.

Use **Settings → Permissions → Kernel sensors** only after reading [Kernel sensors](settings/kernel-sensors.md). A compatible local PawnIO driver is optional. No driver is bundled. Offline setup looks beside the executable for `PawnIO-2.2.0.exe` and, for legacy migration only, `PawnIO-2.0.1.exe`. Use official, independently verified packages. Never turn off Windows protections to install them.

## Private data

New settings use seven days and 512 MiB of local history. Review old limits before changing them. History, logs and manual process dumps can contain sensitive data. Avoid synced directories and do not share raw diagnostics. A dump goes to the local temporary directory. Windows and third-party clients can have their own network activity.

[AI access](settings/ai-access.md) is unchanged. Check the existing switch before connecting a client. A client can transmit tool results to a remote model even though the bridge is local.

## Rebuilding the portable folder

With the Windows MSVC toolchain, SDK, Node and pinned dependencies available, build both targets with the same profile. Run from the repository root in a clean build directory.

```powershell
cargo build --frozen --profile quick -p argus-service --bins
cargo build --frozen --profile quick -p argus --bin argus
node scripts/personal-bundle.mjs
```

Check the output in `target/personal`. Store the hash manifest separately. Move the entire folder outside the build tree before cleaning build artifacts.
