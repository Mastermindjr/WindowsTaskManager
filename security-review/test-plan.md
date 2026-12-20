# Argus Personal · Windows pilot checklist

Use a separate copy of this sheet per PC. Record the Windows edition and build, CPU/GPU, Argus SHA-256, profile, date and result. Leave a box unchecked until the expected result is observed. Use a disposable account without private files for the first run. Keep the Windows 10 PC on a supported security servicing channel.

## 1. Before opening the application · 2 minutes

- [ ] Extract the entire archive to a local, non-synced folder. Keep the previous binary and a backup of any existing Argus data. Do not mix the pilot with a running upstream installation.
- [ ] Open PowerShell in that folder. Compare the output of `Get-FileHash .\argus.exe -Algorithm SHA256` with the separately recorded digest. Stop if it differs.
- [ ] Confirm that Ctrl+Shift+Esc opens Windows Task Manager. Keep Windows security protections enabled.
- [ ] On an existing installation, inventory pending installers, Argus services, scheduled startup grants, PawnIO, history location, AI access and Task Manager redirection before starting. Do not execute cached packages. Back up the configuration and resolve unexpected grants or redirection before continuing.

## 2. Basic · 5 minutes

- [ ] Start `argus.exe` normally. Expect no administrator prompt, downloads or driver installation. **Settings → Permissions** should show Basic.
- [ ] Switch to Spanish and back. Open **About → User guide** with the network disconnected. Expect a local HTML page in English. Follow the links to profiles and sensors.
- [ ] Start Notepad with an empty file. Locate it by name and PID. Verify CPU, RAM, disk, network and GPU graphs where supported. Close only the empty test instance. Confirm that it disappears.
- [ ] Check that update settings, public community links, Task Manager replacement and elevated task identities are unavailable. Memory dumps should be disabled.
- [ ] Check history after a few minutes. Fresh settings should show seven days and 512 MiB. Existing limits should be unchanged. Do not clear existing history to test this.
- [ ] Minimize, restore, close to tray and exit fully. Check Task Manager again. No Argus window should remain after Exit.
- [ ] Optional network check. Compare Resource Monitor → Network with Argus closed, then open, then in the tray for at least two minutes each. Expect no update requests. For stronger evidence collect DNS, TCP, HTTPS and SMB events, including Windows-mediated activity and denied attempts. Resource Monitor alone cannot prove zero egress.

- [ ] Check the logical processor charts at 1240 × 800. The local UI probe measured 61 px of vertical scroll on this view. Verify that every chart can be reached. Repeat after changing DPI and after sleep and resume.
- [ ] Review the history directory, dump destination and log folder. Avoid redirected, shared or synchronized storage. Test retention and clearing only with disposable data. Verify that a restart preserves ordinary preferences.
- [ ] On a disposable network, check mapped drives and UNC paths using controlled test shares. Observe SMB and DNS during automatic icon and version lookup. Do not use an unknown host for this test.

### Optional outbound rule

No firewall setting is changed automatically. If you want an independent block for the portable executable, use an administrator PowerShell in its final folder. Confirm the full path first. Skip this step if a rule with the same name already exists. The rule applies only to this path, not separate helpers, browsers or the AI client. Review any separately installed service executable independently.

```powershell
$program = (Resolve-Path .\argus.exe).Path
$rule = 'ArgusPersonal-Portable-Out'
if (Get-NetFirewallRule -Name $rule -ErrorAction SilentlyContinue) { throw 'Existing rule' }
New-NetFirewallRule -Name $rule -DisplayName 'Argus Personal portable outbound' -Program $program -Direction Outbound -Action Block -Profile Any
```

For rollback, check that the rule you created still points to this copy with `Get-NetFirewallRule -Name $rule | Get-NetFirewallApplicationFilter`. Remove only your own rule with `Remove-NetFirewallRule -Name $rule`. See Microsoft's [creation](https://learn.microsoft.com/en-us/powershell/module/netsecurity/new-netfirewallrule) and [removal](https://learn.microsoft.com/en-us/powershell/module/netsecurity/remove-netfirewallrule) references.

## 3. Profile changes and hardware · optional

- [ ] Exit Argus completely before switching. Run `Argus-Profiles.cmd` and choose 2. Verify Advanced monitoring and a standard Windows token. Decline any setup prompts during the first pass. Opening a profile alone must not install a service.
- [ ] If explicitly testing a service, use a disposable system first. Test cancellation, unavailable readings, denied writes from a standard account and restoration of the previous state. Do not run these tests against critical processes or services.
- [ ] Only after checking compatibility, test the optional kernel sensors. Start without a package. A missing driver should give a local error without a download. See the bundled PawnIO guide before providing any local package.
- [ ] Compare Argus with HWiNFO in separate runs at idle and under the same normal workload. Record CPU package/core temperatures, clocks, voltage, power, fans, GPU sensors, memory and disk health. Match units and sampling windows. Mark unavailable sensors explicitly. Keep HWiNFO if required readings differ without explanation.
- [ ] Choose 3 after exiting. Verify Advanced administration. Inspect high-privilege choices and cancel the warning without launching anything. Request a dump of an empty Notepad instance and cancel. Check that no dump was created.
- [ ] Exit and start the executable directly. Expect the saved startup profile (Basic on first use). Recheck Ctrl+Shift+Esc. Optional services and shared drivers may remain installed. Switching profiles does not uninstall them.
- [ ] Before enabling a service on a personal PC, check the installed version, account authorization, cancellation, upgrades from the old pipe and direct request rejection in a disposable environment. A profile is a client feature selection. The service authorizes reads by Windows account and requires high integrity for mutations. Other processes under an authorized account may request readings. If this is unacceptable, keep the service uninstalled.

### 3.1 Saved profiles, elevation and rollback

Use a disposable Windows session for authorization, setup, sign-in and recovery tests. Keep AI access off throughout. Test Windows 10 and Windows 11 separately.

- [ ] Choose **Startup profile → Advanced monitoring**. Exit completely. Launch normally and verify the profile and standard Windows rights. Launch Basic from the selector once and check that the next regular launch still uses monitoring.
- [ ] Turn on **Start when signing in to Windows**. Sign out and in. Expect one tray instance with the saved profile. Disable the option and confirm that the next sign-in does not start Argus.
- [ ] From a standard session of a split-token administrator, cancel **Elevate once** at the Windows prompt. The original process must remain. Approve on a second attempt. Verify Advanced administration and elevated rights, then **Return to standard**. Verify the previous profile and standard rights. No permanent authorization should have been created.
- [ ] Choose Advanced administration as default, exit and restart. Confirm standard rights until **Allow running as administrator** is explicitly authorized. Check an ordinary shortcut and sign-in after authorization. Check Basic once with the launcher and confirm that it stays standard. Return to administration and revoke the permanent authorization. Verify a fresh startup is standard again.
- [ ] With the privileged service installed, sensors off and administrative rights, click **Browse** on the PawnIO card. Cancel the picker and check that the path stays unchanged. Select a harmless unrelated file and check that selection alone does nothing. Confirm installation on the disposable system and expect rejection without execution.
- [ ] On a disposable PC with no registered driver, paste the quoted full path to the verified official installer. Cancel the confirmation and verify the driver remains absent. Repeat and confirm installation. Check readings after separately enabling the sensors. Disable readings and close other monitors. After at least 65 seconds, select the same installer for removal. Check the installed driver and reboot if required.
- [ ] Keep a verified copy of `argus-taskmgr-recover.exe` outside the app folder. Confirm native Task Manager works before enabling replacement. In Advanced administration with the authorized service installed, cancel the replacement prompt first. Then approve only on the test PC and record the recovery path.
- [ ] Test Ctrl+Shift+Esc and the taskbar menu with Argus running, closed and after reboot. Test **Open Windows Task Manager** and the in-app restore action. Re-enable, exit the UI and test the independent recovery executable with the GUI unavailable. Verify native Task Manager opens again after reboot. Do not remove any other program's redirection.
- [ ] Return the default to Basic, revoke startup grants and disable automatic sign-in launch. Restore the native manager before removing the service. Check that rollback preserved settings, history and other applications.

## 4. Codex CLI and GPT-6 Luna · no persistent registration

Run the following PowerShell in the extracted folder. Use a path without apostrophes. The command-line override lasts for one command. It does not change the normal Codex configuration.

```powershell
$exe = (Resolve-Path .\argus.exe).Path
$argusConfig = "mcp_servers.argus_personal_test={ command = '$exe', args = ['--mcp'] }"
codex --version
codex mcp get argus_personal_test -c $argusConfig --json
```

- [ ] Confirm stdio, the intended executable and the single argument `--mcp`. This checks configuration only.
- [ ] For discovery, keep Argus closed or AI access off. Use a clean workspace and a Codex account with access to `gpt-6-luna`. The client can contact a cloud model. Do not provide private files, process details or history. Start the session below.

```powershell
codex -m gpt-6-luna -s read-only -c $argusConfig
```

- [ ] Use `/mcp` to check the connector. Ask “List the names of the tools advertised by argus_personal_test. Do not call tools, read files or run commands.” Expect ten read-only tools, including `get_overview`, `list_processes`, `get_process`, five history tools, `list_services` and `list_startup_items`. Verify against the client tool list. Discovery can succeed with sharing off.
- [ ] Negative test with the desktop closed. Ask for a single `get_overview` call. Expect an unavailable result. Stop if actual data appears.
- [ ] Optional end-to-end test **only with synthetic data on an isolated test machine**. The complete tool response may be sent to the model provider, even if the answer is short. Start Argus as the same Windows user and enable **Settings → AI access → Allow AI clients**. Ask “Call only argus_personal_test.get_overview once. Return only whether CPU and memory readings are present.” Confirm a real tool call and the last query indicator. Avoid process details, history, file tools and shell access.
- [ ] Disable AI access again, verify the next call fails and exit Codex. Start a normal session without the override to verify cleanup. If the model is unavailable, record that separately from a connector failure. Do not substitute another model silently.

The UI fixture alone does not feed the MCP sampler. For the optional live test use a disposable Windows environment with only test workloads and no personal data. A response about a missing first sample means the bridge responded but readings are not yet available.

## 5. Stop and rollback

- [ ] Stop on unexplained traffic, unexpected elevation, persistent changes or data loss. Exit the tray application. Keep redacted evidence locally and restore the known-good copy and backed-up settings.
- [ ] Leave native Task Manager enabled after testing. If Argus is unavailable, run the verified standalone recovery executable and approve Windows consent. Check Ctrl+Shift+Esc before deleting or moving files.
