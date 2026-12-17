# Security policy

## Supported versions

Security fixes ship in the latest stable version and in prereleases on the beta channel. Older versions receive no separate patches.

## Reporting a vulnerability

Use [GitHub private vulnerability reporting](https://github.com/Ray-lea/Argus/security/advisories/new) or email [security@argustask.com](mailto:security@argustask.com). Include the following details where possible.

- Argus version and Windows build from `winver`
- Required access, such as a local standard account, another Windows account or a low-integrity process
- Reproduction steps or proof of concept
- Potential impact

We will acknowledge and assess reports as soon as possible. Keep details confidential until a fix ships. We will credit reporters in the advisory if they wish.

## Priority areas

- The [privileged service](../docs/architecture/privileged-service.md) runs as LocalSystem and exposes fixed administrative operations to one authorized Windows account over a local named pipe. Report unauthorized access, privilege escalation, arbitrary code execution or arbitrary file writes.
- Task Manager replacement uses the IFEO Debugger value for `taskmgr.exe` and installs launcher and recovery tools in a protected directory.
- Elevated maintenance helpers install, update and remove the service and Task Manager replacement.
- In-app updates must verify the installer signature against the embedded key and match the signed version to the update manifest. Report any bypass.
- Installer and uninstaller hooks live in `packaging/windows/installer-hooks.nsh`.

## Out of scope

- Attacks requiring existing administrator rights or physical access.
- Intended administrative operations by the authorized account, such as ending processes or controlling services.
- Availability and privacy of third-party GitHub proxies. [Update signature verification](../docs/guide/settings/updates.md) protects downloads against tampering.
