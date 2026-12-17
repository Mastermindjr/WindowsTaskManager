# Collection and data models

Read `docs/architecture/core.md` and its hardware, process, history and operations pages for implementation details.

- Use native NT and Win32 APIs without WMI. Support standard accounts and return missing values when processes or devices cannot be opened.
- Compile models and collection traits unconditionally for `pnpm check:portable`. Gate NT and Win32 collection and control with `#[cfg(windows)]`. Return structured errors from controls, handle scanning and services without translating via tr!. Update UI adapters and tests with serde types.
- Add Windows features to the root Cargo.toml workspace dependencies. Pass only raw handles between workspace windows 0.101 and vendored GPUI 0.62. See `docs/development/gpui/vendor.md`.
- Read MSR and SMU data such as core temperatures and CPU voltage only through fixed PawnIO modules in the privileged service. See `docs/guide/hardware-data.md`. Never query PDH `\Thermal Zone Information(*)`. On some laptops acpi.sys locks passive throttling until reboot (issue 218). Use only kernel sensors for CPU temperature.
- Preserve GPU prefetch, process snapshot order and original timestamps in `Collector::sample_unsealed`. Reuse priority and efficiency attributes in the background. Measure new work and bound retained caches and high-water buffers.
- Match CPU and CPU_* EMI meters case-insensitively only on ARM64. Keep CPU_RAILS off on x64. Verify chip ownership in sensor sources logs before mapping GPU or NPU meters. Avoid undocumented SchedulingClass for Intel LP E cores. Check cache topology on new hybrid architectures.
- Enumerate sessions on the SessionTracker worker. Never move this to sampling or read user ownership from every process token. On development machines test only sessions_to_end. Never invoke sessions::sign_out or tests using ExitWindowsEx or WTSLogoffSession.
- Allow disk temperature and NVMe requests by controller driver (stornvme, storahci, atapi and documented peers). Do not rely on bus type or add Intel RST/VMD or other third-party drivers. Confirm mainstream tools routinely issue new storage or GPU queries or restrict them by driver. Isolate physical opens, geometry and volume queries on workers. Avoid periodic reopens on healthy drives.
- Never wake powered-down GPUs or prevent disk spindown during sampling. Put GPU requests under Access::Read in GpuTracker::sample. Restrict vendor calls via VendorGpu::sample. HybridDiscrete and RuntimePowerManagement cannot establish display output. Gate periodic disk requests on existing power state and HDD I/O counters. Avoid GetDevicePowerState on unfiltered drives.
- Ensure no callbacks remain before unloading IGCL, ADL or NVML. Keep ControlLib.dll pinned with Library::pin. Check Application Error 1000 and %LOCALAPPDATA%\CrashDumps. Input methods may inject unrelated CrashRpt dialogs.
- GUI and service network ETW sessions are independent. Clean stale sessions of the same name before starting. Use stop_network_session before exit or update installation. Never stop the other owner's session.
- Verify PID and start time through actions::open_with_policy or open_verified before mutations. Never offer or invoke NtResumeProcess for Windows-frozen packages (process::frozen).
- Run handles::scan only in a terminable helper process. Keep it off UI, sampling and service threads. Never close source-process handles. Preserve PID and start time during merging and termination.
- Close cached handles when a process disappears or its snapshot thread count reaches zero. Never cache zero-thread records. Obtain paths through verified handles or two snapshots bracketing the read. Verification after reading alone is insufficient. Run the rules engine on a separate host thread.
- Maintain in-place compatibility with 0.8.0 v3/v4 and ARGWCH01. Compare against VERSION, V3_VERSION, MINUTE_VERSION and V4_VERSION constants. Update index scans, incremental checkpoints and tail recovery with v5 packet changes. Preserve v3 fixed strides. Validate collection and history with the examples in `docs/development/README.md`. Alternate at least three history comparisons with --trace.
- The x64 i5-13500HX, direct RTX 4060 and NVMe-only setup cannot verify ARM64 EMI, LP E cores, hybrid GPU D3 or HDD spindown. Report relevant outstanding hardware tests.

## Diagnostics

Use `argus_core::diagnostics` and follow root privacy rules. Escape and bound only directly involved files, directories and registry keys with `diagnostics::path`. Never extract paths from arbitrary errors. Rate-limit repeated failures with `diagnostics::warn` instead of an exhaustible global count.

## File and protocol versions

History, watch and privileged service IPC versions change at most once after the last release tag. New formats start at v1 and stay there until publication.

- Check `git show <last-tag>:<file>` first. If already higher, reuse that version for further incompatible edits without intermediate compatibility or another breaking marker.
- Only development scripts clear obsolete development layouts. Increment the corresponding revision in `scripts/dev-data.json` in the same commit. Register new categories in KINDS in `scripts/dev-data.mjs`. Remind users to restart start.bat because running scripts do not reload themselves.
- If an IPC version is reused, an installed development service with the previous layout cannot be detected by version. Remind the user to reinstall it as administrator.
