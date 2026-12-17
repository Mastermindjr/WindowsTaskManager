# Application layer

See `docs/architecture/host.md` for ownership, sampling and tasks.

- Keep orchestration in `src/commands.rs`, host traits in `src/ports.rs`, settings, preferences and sampling controls portable for `pnpm check:portable`. Gate Win32 implementations with `#[cfg(windows)]`. Never fake success on unsupported platforms.
- Launch standard processes from elevated ones only through `argus_app::tasks`. Inherit the desktop shell token and rebuild the environment. Reserve `CreateRestrictedToken(LUA_TOKEN)` for a missing shell because the filtered token stays in the elevated session, changing mapped drives and denying QueryDosDevice.
- Never route administrator, alternate-user, SYSTEM, TrustedInstaller or all-privileges launches through ArgusPrivileged. Use `ImpersonationScope` on workers and call `revert_now` before CreateProcessWithTokenW. Serialize only elevated and multi-identity tasks with RUNNING.
- Logs showing standard user (elevated split token) or (no split token) alongside access denied for paths.device_mapping indicate a filtered token. Shell launches show standard user (limited split token).
- Define proxy presets only in `PROXY_PRESETS` in `src/config.rs`. Compare a real release file byte for byte with a direct download before adding a proxy.
