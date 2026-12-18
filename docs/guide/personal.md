# Argus Personal

Use **About → User guide** to open the bundled English help. Keep the help directory beside the executable. Some reference pages and screenshots describe upstream features. The following differences apply to this build.

## Starting a session

Open `argus.exe` for Basic. To switch, choose **Exit Argus** first, including when the window is hidden in the tray. Run `Argus-Profiles.cmd`, pick a number and check **Settings → Permissions**. Starting another copy while the first is running does not change its profile.

| Profile | Launch argument | Capabilities |
| --- | --- | --- |
| Basic | None | Normal Windows permissions, live monitoring, local history and ordinary tasks |
| Advanced monitoring | `--profile=monitoring` | Adds optional service queries and kernel sensors. Privileged mutations are refused for a standard caller. |
| Advanced administration | `--profile=administration` | Adds advanced task identities and confirmed dumps. Service mutations require an elevated caller. |

The selector never grants Windows rights. Run the program normally. If you start an elevated process externally it retains its Windows rights, including in Basic. Profiles limit application features and do not sandbox other programs. A service or driver you explicitly install can remain installed across sessions. A full exit discards the profile selection. Use the same advanced profile for uninstalling an optional service. Keep Windows Task Manager as the default during this pilot.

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
