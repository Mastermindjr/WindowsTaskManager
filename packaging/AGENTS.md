# Installer

Follow the root restrictions on running installers and Git Bash path conversion. Verify installation and removal with silent tests in `release.yml` and in a VM. To exercise uninstall branches, use NSIS `makensis` with substitute service registry keys and Program Files paths. Write test output only to temporary directories.

The hooks in `windows/installer-hooks.nsh` cannot read JSON catalogs. Maintain prompts in `locales/<tag>/installer.json`. Packaging generates NSIS `LangString` entries. Use `ARGUS_TEXT` to reference their keys.
